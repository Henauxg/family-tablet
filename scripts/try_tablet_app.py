"""Tries the tablet's app for real, on an emulator or on a tablet: `just try-tablet-app`.

See docs/tablet.md. Everything it makes goes in target/try-tablet-app.
"""

import _thread
import argparse
import base64
import contextlib
import ctypes
import http.client
import http.server
import json
import os
import platform
import re
import shlex
import shutil
import signal
import socket
import struct
import subprocess
import sys
import threading
import time
import urllib.request
import xml.etree.ElementTree as ElementTree
from collections.abc import Callable, Iterator
from pathlib import Path
from typing import IO, Any, TypeVar

ROOT = Path(__file__).resolve().parent.parent
WORK = ROOT / "target" / "try-tablet-app"
FAILURES = WORK / "failures"
APK = ROOT / "android/tablet/build/outputs/apk/debug/tablet-debug.apk"

APP = "app.familytablet.tablet"
SCREEN = f"{APP}/.TabletActivity"
OWNER = f"{APP}/.AdminReceiver"
WORD = "famille"
MEMBER, PASSWORD = "Marie", "Four random words 47"

ANDROID = "android-36"
IMAGE = "google_apis_tablet"
# The emulator takes 3.2 GB.
NEEDED_MEMORY_MB = 3500
LEAST_MEMORY_MB = 300

# A page with this address may use the microphone without HTTPS.
TABLET_PORT = 3519
TABLET_ADDRESS = f"http://localhost:{TABLET_PORT}"

HOME, BACK, VOLUME_UP, VOLUME_DOWN, POWER = 3, 4, 24, 25, 26
DELETE, END_OF_LINE, ENTER, MUTE, APP_SWITCHER, ASSISTANT = 67, 123, 66, 164, 187, 219
# Music, and calls.
CALL_STREAMS = (3, 0)

T = TypeVar("T")


class Stop(Exception):
    """The trial cannot go on. The message says why."""


def wait_for(what: str, get: Callable[[], T], seconds: float = 60) -> T:
    """The first answer of `get` that is true. A slow tablet can fail to answer at all."""
    end = time.monotonic() + seconds
    problem = ""
    while True:
        try:
            if answer := get():
                return answer
            problem = ""
        except (Stop, OSError, ValueError, http.client.HTTPException) as error:
            problem = f" ({error})"
        if time.monotonic() > end:
            raise Stop(f"not after {seconds:.0f} s: {what}{problem}")
        time.sleep(0.5)


def happens(get: Callable[[], object], seconds: float) -> bool:
    try:
        return bool(wait_for("", get, seconds))
    except Stop:
        return False


def free_port() -> int:
    with socket.socket() as probe:
        probe.bind(("127.0.0.1", 0))
        return probe.getsockname()[1]


def free_memory_mb() -> int | None:
    """What programs can still take, or nothing where the system does not say."""
    if sys.platform == "win32":

        class Status(ctypes.Structure):
            _fields_ = [("length", ctypes.c_ulong), ("load", ctypes.c_ulong)] + [
                (name, ctypes.c_ulonglong)
                for name in (
                    "total",
                    "available",
                    "total_reserved",
                    "available_reserved",
                    "total_virtual",
                    "available_virtual",
                    "available_extended",
                )
            ]

        status = Status(length=ctypes.sizeof(Status))
        ctypes.windll.kernel32.GlobalMemoryStatusEx(ctypes.byref(status))
        # Windows refuses memory once all of it is reserved, even when some is not in use.
        return min(status.available, status.available_reserved) >> 20
    with contextlib.suppress(OSError):
        found = re.search(r"MemAvailable:\s+(\d+) kB", Path("/proc/meminfo").read_text())
        return int(found[1]) >> 10 if found else None
    return None


def start(command: list[str | Path], log: IO[bytes], **options: Any) -> subprocess.Popen[bytes]:
    """Starts a program that `stop` can end with the programs it started itself."""
    if sys.platform == "win32":
        options["creationflags"] = subprocess.CREATE_NEW_PROCESS_GROUP
    else:
        options["start_new_session"] = True
    return subprocess.Popen(
        command, stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, **options
    )


def stop(program: subprocess.Popen[bytes]) -> None:
    if sys.platform == "win32":
        subprocess.run(["taskkill", "/T", "/F", "/PID", str(program.pid)], capture_output=True)
    else:
        with contextlib.suppress(ProcessLookupError):
            os.killpg(program.pid, signal.SIGKILL)
    program.wait()


def remove_folder(folder: Path) -> None:
    """Windows keeps a file for a moment after its program ends."""
    for _ in range(20):
        shutil.rmtree(folder, ignore_errors=True)
        if not folder.exists():
            return
        time.sleep(0.5)
    raise Stop(f"cannot remove {folder}: does an earlier trial still run?")


def ask_page(port: int, address_part: str, script: str) -> Any:
    """Runs a script in a page of the browser, or web view, that is debugged at the port."""
    with urllib.request.urlopen(f"http://127.0.0.1:{port}/json", timeout=8) as answer:
        targets = json.load(answer)
    pages = [t for t in targets if t["type"] == "page" and address_part in t["url"]]
    if not pages:
        raise Stop("the page is not open")
    path = "/" + pages[0]["webSocketDebuggerUrl"].split("/", 3)[3]
    question = {"expression": script, "returnByValue": True, "awaitPromise": True}
    message = {"id": 1, "method": "Runtime.evaluate", "params": question}
    with socket.create_connection(("127.0.0.1", port), timeout=8) as connection:
        with connection.makefile("rb") as answers:
            open_socket(connection, answers, f"127.0.0.1:{port}", path)
            send_text(connection, json.dumps(message))
            result = json.loads(read_text(answers))
    if "error" in result or "exceptionDetails" in result["result"]:
        raise Stop(f"the page refused `{script}`: {result}")
    return result["result"]["result"].get("value")


def open_socket(connection: socket.socket, answers: IO[bytes], host: str, path: str) -> None:
    key = base64.b64encode(os.urandom(16)).decode()
    lines = [
        f"GET {path} HTTP/1.1",
        f"Host: {host}",
        "Upgrade: websocket",
        "Connection: Upgrade",
        f"Sec-WebSocket-Key: {key}",
        "Sec-WebSocket-Version: 13",
    ]
    connection.sendall(("\r\n".join(lines) + "\r\n\r\n").encode())
    if b" 101 " not in answers.readline():
        raise Stop("the page refuses to be debugged")
    while answers.readline().strip():
        pass


def send_text(connection: socket.socket, text: str) -> None:
    data = text.encode()
    size = len(data)
    length = bytes([0x80 | size]) if size < 126 else b"\xfe" + struct.pack(">H", size)
    # An all-zero mask, which leaves the text as it is: the rules only ask for one.
    connection.sendall(b"\x81" + length + bytes(4) + data)


def read_text(answers: IO[bytes]) -> bytes:
    text = b""
    while True:
        first, size = read_exactly(answers, 2)
        if size == 126:
            (size,) = struct.unpack(">H", read_exactly(answers, 2))
        elif size == 127:
            (size,) = struct.unpack(">Q", read_exactly(answers, 8))
        text += read_exactly(answers, size)
        if first & 0x80:
            return text


def read_exactly(answers: IO[bytes], size: int) -> bytes:
    data = answers.read(size)
    if len(data) < size:
        raise Stop("the page closed the connection")
    return data


class Server:
    """The family's server, with one member and one contact."""

    def __init__(self) -> None:
        target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target"))
        self.program = target / "debug" / f"family_tablet_server{'.exe' if os.name == 'nt' else ''}"
        self.port = free_port()
        self.host = f"localhost:{self.port}"
        self.log_file = WORK / "server.log"
        self.cookie = ""
        # The real relay and the real Firebase account stay out of a trial.
        kept = {k: v for k, v in os.environ.items() if not k.startswith("FAMILY_TABLET_")}
        self.environment = kept | {
            "FAMILY_TABLET_ADDRESS": f"127.0.0.1:{self.port}",
            "FAMILY_TABLET_DATA_FOLDER": str(WORK / "data"),
            "FAMILY_TABLET_ALLOW_HTTP": "true",
            "NO_COLOR": "1",
        }

    @contextlib.contextmanager
    def running(self) -> Iterator[None]:
        remove_folder(WORK / "data")
        subprocess.run(
            [self.program, "add-member", MEMBER],
            input=PASSWORD.encode() + b"\n",
            env=self.environment,
            cwd=ROOT,
            capture_output=True,
            check=True,
        )
        with self.log_file.open("wb") as log:
            program = start([self.program], log, env=self.environment, cwd=ROOT)
            try:
                wait_for("the server answers", lambda: self.ask("GET", "/health"))
                self.sign_in()
                self.ask("POST", "/api/contacts", {"name": MEMBER, "member": 1})
                yield
            finally:
                stop(program)

    def sign_in(self) -> None:
        self.ask("POST", "/api/session", {"name": MEMBER, "password": PASSWORD})

    def ask(self, method: str, path: str, content: object = None) -> str:
        """Asks as the back-end's page does."""
        headers = {"Host": self.host, "Origin": f"http://{self.host}", "Cookie": self.cookie}
        data = None
        if content is not None:
            headers["Content-Type"] = "application/json"
            data = json.dumps(content).encode()
        address = f"http://127.0.0.1:{self.port}{path}"
        request = urllib.request.Request(address, data, headers, method=method)
        with urllib.request.urlopen(request, timeout=10) as answer:
            if cookie := answer.headers["Set-Cookie"]:
                self.cookie = cookie.split(";")[0]
            return answer.read().decode()

    def last_call(self) -> int:
        calls = re.findall(r"a call rings.*?\bcall=(\d+)", self.log_file.read_text("utf-8"))
        return int(calls[-1]) if calls else 0


class Browser:
    """The back-end in a browser without a window, with a false camera and a false microphone."""

    def __init__(self, program: str, server: Server) -> None:
        self.program = program
        self.server = server
        self.port = free_port()

    @staticmethod
    def find() -> str | None:
        for name in ("google-chrome", "chromium", "chromium-browser", "microsoft-edge", "chrome"):
            if program := shutil.which(name):
                return program
        folders = [os.environ.get(n) for n in ("PROGRAMFILES", "PROGRAMFILES(X86)", "LOCALAPPDATA")]
        for folder in filter(None, folders):
            for name in ("Google/Chrome/Application/chrome", "Microsoft/Edge/Application/msedge"):
                program = Path(folder) / f"{name}.exe"
                if program.exists():
                    return str(program)
        return None

    @contextlib.contextmanager
    def running(self) -> Iterator[None]:
        remove_folder(WORK / "browser")
        command = [
            self.program,
            "--headless=new",
            "--mute-audio",
            "--no-first-run",
            f"--remote-debugging-port={self.port}",
            f"--user-data-dir={WORK / 'browser'}",
            "--use-fake-device-for-media-stream",
            "--use-fake-ui-for-media-stream",
            "--disable-background-timer-throttling",
            "--disable-renderer-backgrounding",
            f"http://{self.server.host}/",
        ]
        with (WORK / "browser.log").open("wb") as log:
            program = start(command, log)
            try:
                member = json.dumps(json.dumps({"name": MEMBER, "password": PASSWORD}))
                sign_in = (
                    "fetch('/api/session', {method: 'POST', "
                    f"headers: {{'Content-Type': 'application/json'}}, body: {member}}})"
                    ".then(answer => answer.ok)"
                )
                wait_for("the browser signs in", lambda: self.ask(sign_in))
                self.ask("void setTimeout(() => location.reload(), 100)")
                wait_for("the back-end shows", lambda: self.ask("!!document.querySelector('nav')"))
                yield
            finally:
                stop(program)

    def ask(self, script: str) -> Any:
        return ask_page(self.port, self.server.host, script)

    def press(self, button: str) -> None:
        script = (
            "[...document.querySelectorAll('.call-card button')]"
            f".filter(b => b.textContent.trim() === {json.dumps(button)})"
            ".map(b => b.click()).length"
        )
        wait_for(f"the back-end's button « {button} »", lambda: self.ask(script))


class View:
    def __init__(self, node: ElementTree.Element) -> None:
        self.text = node.get("text", "")
        left, top, right, bottom = map(int, re.findall(r"\d+", node.get("bounds", "")))
        self.center = ((left + right) // 2, (top + bottom) // 2)


class Device:
    """A tablet that `adb` reaches."""

    def __init__(self, adb: str, serial: str, adb_port: int | None) -> None:
        self.command = [adb, *(["-P", str(adb_port)] if adb_port else []), "-s", serial]
        self.page_port = free_port()

    def adb(self, *arguments: str | Path, seconds: float = 90) -> str:
        command = [*self.command, *map(str, arguments)]
        try:
            done = subprocess.run(
                command, capture_output=True, timeout=seconds, stdin=subprocess.DEVNULL
            )
        except subprocess.TimeoutExpired:
            raise Stop(f"the tablet does not answer: adb {arguments[0]}") from None
        return (done.stdout + done.stderr).decode(errors="replace").strip()

    def shell(self, command: str) -> str:
        return self.adb("shell", command)

    def press(self, *keys: int) -> None:
        self.shell("input keyevent " + " ".join(map(str, keys)))

    def tap(self, x: int, y: int) -> None:
        self.shell(f"input tap {x} {y}")

    def swipe(
        self, start: tuple[float, float], end: tuple[float, float], milliseconds: int
    ) -> None:
        """Positions are parts of the screen's width and height."""
        width, height = self.size()
        points = [start[0] * width, start[1] * height, end[0] * width, end[1] * height]
        self.shell("input swipe " + " ".join(str(int(p)) for p in points) + f" {milliseconds}")

    def size(self) -> tuple[int, int]:
        found = re.search(r"\bcur=(\d+)x(\d+)", self.shell("dumpsys window displays"))
        if not found:
            raise Stop("the tablet does not give the size of its screen")
        return int(found[1]), int(found[2])

    def navigate_with(self, way: str) -> None:
        """The buttons at the bottom of the screen, or the gestures: `threebutton`, `gestural`."""
        overlay = f"com.android.internal.systemui.navbar.{way}"
        self.shell(f"cmd overlay enable-exclusive --category {overlay}")

    # What Android says.

    def front(self) -> str:
        found = re.search(r"topResumedActivity=.*?\{\S+ \S+ (\S+/\S+)", self.activities())
        return found[1] if found else ""

    def is_locked(self) -> bool:
        return "mLockTaskModeState=LOCKED" in self.activities()

    def activities(self) -> str:
        return self.shell("dumpsys activity activities")

    def is_kept(self) -> bool:
        """Whether nobody can leave the app, which is in front and takes the touches."""
        windows = self.shell("dumpsys window")
        focus = re.search(r"mCurrentFocus=.*", windows)
        is_in_front = focus is not None and f"{APP}/" in focus[0]
        return is_in_front and not shows_bar(windows) and self.is_locked()

    def is_awake(self) -> bool:
        return "mWakefulness=Awake" in self.shell("dumpsys power")

    def volumes(self) -> list[int]:
        """Those of the streams that a call can use."""
        return [self.audio(f"get-stream-volume {stream}") for stream in CALL_STREAMS]

    def loudest(self) -> list[int]:
        return [self.audio(f"get-max-volume {stream}") for stream in CALL_STREAMS]

    def turn_down(self) -> None:
        for stream in CALL_STREAMS:
            self.shell(f"cmd audio set-volume {stream} 1")

    def audio(self, question: str) -> int:
        answer = self.shell(f"cmd audio {question}")
        found = re.search(r"-> (\d+)", answer)
        if not found:
            raise Stop(f"no volume: {answer}")
        return int(found[1])

    # The app's own screens.

    def shows(self, view: str) -> bool:
        screen = self.shell(f"dumpsys activity {SCREEN}")
        found = re.search(rf"\{{[0-9a-f]+ ([VGI])[^}}]*:id/{view}[ }}]", screen)
        if not found:
            raise Stop(f"the app has no `{view}`")
        return found[1] == "V"

    def view(self, name: str) -> View:
        """What the screen shows under this id, by Android's list of what can be touched."""
        views = self.views()
        if "aerr_wait" in views:
            # Android asks whether to wait for a slow program, over everything else.
            self.tap(*views["aerr_wait"].center)
            views = self.views()
        if name not in views:
            raise Stop("it is not on the screen")
        return views[name]

    def views(self) -> dict[str, View]:
        file = "/data/local/tmp/family-tablet-views.xml"
        text = self.shell(f"rm -f {file}; uiautomator dump {file} >/dev/null 2>&1; cat {file}")
        try:
            nodes = ElementTree.fromstring(text).iter("node")
        except ElementTree.ParseError:
            raise Stop("Android does not list what the screen shows") from None
        return {node.get("resource-id", "").rpartition("/")[2]: View(node) for node in nodes}

    def touch(self, name: str) -> None:
        self.tap(*wait_for(f"`{name}` shows", lambda: self.view(name).center))
        time.sleep(0.5)

    def type_in(self, name: str, text: str) -> None:
        def is_typed() -> bool:
            return self.view(name).text == text

        self.touch(name)
        self.type(text, is_typed)

    def type(self, text: str, is_typed: Callable[[], bool]) -> None:
        """A slow tablet can type a letter twice: it then types everything again."""
        for _ in range(5):
            self.press(END_OF_LINE, *[DELETE] * 40)
            self.shell("input text " + shlex.quote(text))
            if happens(is_typed, 5):
                return
        raise Stop(f"the tablet does not type `{text}`")

    # The page.

    def page(self, script: str) -> Any:
        process = self.shell(f"pidof {APP}").split()
        if not process:
            raise Stop("the app does not run")
        page = f"localabstract:webview_devtools_remote_{process[0]}"
        self.adb("forward", f"tcp:{self.page_port}", page)
        return ask_page(self.page_port, "/tablette", script)

    def touch_page(self, selector: str) -> None:
        """A real touch, which goes to whatever is over the page."""
        script = (
            f"(box => [box.x + box.width / 2, box.y + box.height / 2])"
            f"(document.querySelector({json.dumps(selector)}).getBoundingClientRect())"
            ".map(position => Math.round(position * devicePixelRatio))"
        )
        self.tap(*self.page(script))

    # The way to the server.

    def connect(self, port: int) -> None:
        """Gives the tablet's own `TABLET_PORT` to a port of this computer."""
        raise NotImplementedError

    def disconnect(self) -> None:
        raise NotImplementedError

    # Its life.

    def wait_for_start(self) -> None:
        wait_for("Android starts", lambda: self.shell("getprop sys.boot_completed") == "1", 420)

    def restart(self) -> None:
        def start_id() -> str:
            answer = self.shell("cat /proc/sys/kernel/random/boot_id")
            return answer if re.fullmatch(r"[0-9a-f-]{36}", answer) else ""

        old = wait_for("Android says which start it is", start_id)
        self.adb("reboot")
        wait_for("the tablet restarts", lambda: start_id() not in ("", old), 420)
        self.wait_for_start()

    def stop_app(self) -> None:
        """As after a crash. Android refuses to stop the app that holds the lock."""
        old = self.shell(f"pidof {APP}")
        self.shell(f"run-as {APP} kill -9 {old}")
        wait_for("the app starts again", lambda: self.shell(f"pidof {APP}") not in ("", old))

    def save(self, name: str) -> None:
        with contextlib.suppress(subprocess.TimeoutExpired):
            command = [*self.command, "exec-out", "screencap", "-p"]
            picture = subprocess.run(command, capture_output=True, timeout=30).stdout
            (FAILURES / f"{name}.png").write_bytes(picture)
        with contextlib.suppress(Stop):
            log = self.adb("logcat", "-d", "-b", "main,system,events,crash", "-v", "time")
            (FAILURES / f"{name}.log").write_text(log, "utf-8")


def shows_bar(windows: str) -> bool:
    """Whether Android's own bar, with its buttons or its apps, is over the app."""
    bars = [w for w in windows.split("  Window #") if re.match(r".*(Taskbar|NavigationBar)", w)]
    return any("isVisible=true" in bar for bar in bars)


class PluggedTablet(Device):
    def connect(self, port: int) -> None:
        self.adb("reverse", f"tcp:{TABLET_PORT}", f"tcp:{port}")

    def disconnect(self) -> None:
        self.adb("reverse", "--remove", f"tcp:{TABLET_PORT}")


class Emulator(Device):
    # `adb reverse` can hang all of adb during a call, and this needs no adb.
    def connect(self, port: int) -> None:
        self.disconnect()
        relay = f"nc -s 127.0.0.1 -p {TABLET_PORT} -L nc 10.0.2.2 {port}"
        self.shell(f"nohup setsid {relay} >/dev/null 2>&1 </dev/null &")

    def disconnect(self) -> None:
        self.shell("pkill -x nc")


def sdk() -> Path:
    for name in ("ANDROID_HOME", "ANDROID_SDK_ROOT"):
        if folder := os.environ.get(name):
            return Path(folder)
    raise Stop("ANDROID_HOME does not say where the Android SDK is: see .env.example")


def tool(folder: str, name: str) -> str:
    program = sdk() / folder / (name + (".exe" if os.name == "nt" else ""))
    if not program.exists():
        raise Stop(f"the Android SDK has no {folder}: install it with `sdkmanager {folder}`")
    return str(program)


@contextlib.contextmanager
def emulator() -> Iterator[Device]:
    """A new tablet with Android 16, which leaves nothing behind."""
    adb, program = tool("platform-tools", "adb"), tool("emulator", "emulator")
    processor = "arm64-v8a" if platform.machine().lower() in ("arm64", "aarch64") else "x86_64"
    image = f"system-images/{ANDROID}/{IMAGE}/{processor}/"
    if not (sdk() / image).exists():
        package = f"system-images;{ANDROID};{IMAGE};{processor}"
        raise Stop(f'the emulator needs an Android: `sdkmanager "{package}"`')
    memory = free_memory_mb()
    if memory is not None and memory < NEEDED_MEMORY_MB:
        raise Stop(
            f"{memory} MB of memory are free, and the emulator needs {NEEDED_MEMORY_MB}: "
            "close some programs first"
        )

    machines = WORK / "avd"
    remove_folder(machines)
    machine = machines / "tablet.avd"
    machine.mkdir(parents=True)
    (machines / "tablet.ini").write_text(f"path={machine}\ntarget={ANDROID}\n", "utf-8")
    settings = {
        "abi.type": processor,
        "hw.cpu.arch": processor.replace("arm64-v8a", "arm64"),
        "hw.cpu.ncore": 4,
        "hw.ramSize": "2560M",
        "disk.dataPartition.size": "4G",
        "hw.lcd.width": 1280,
        "hw.lcd.height": 800,
        "hw.lcd.density": 213,
        "hw.initialOrientation": "landscape",
        "hw.audioInput": "yes",
        "hw.camera.front": "emulated",
        "image.sysdir.1": image,
        "tag.id": IMAGE,
    }
    lines = [f"{name}={value}\n" for name, value in settings.items()]
    (machine / "config.ini").write_text("".join(lines), "utf-8")

    port, adb_port = emulator_port(), free_port()
    environment = os.environ | {
        "ANDROID_AVD_HOME": str(machines),
        "ANDROID_SDK_ROOT": str(sdk()),
        # Its own, so that nothing here touches the devices of another program.
        "ANDROID_ADB_SERVER_PORT": str(adb_port),
    }
    options = "-no-window -no-snapshot -no-boot-anim -no-metrics -no-audio"
    options += " -gpu swiftshader_indirect"
    command = [program, "-avd", "tablet", "-port", str(port), *options.split()]
    subprocess.run([adb, "-P", str(adb_port), "start-server"], capture_output=True)
    done = threading.Event()
    with (WORK / "emulator.log").open("wb") as log:
        running = start(command, log, env=environment)
        guard = threading.Thread(target=guard_memory, args=(running, done))
        guard.start()
        try:
            device = Emulator(adb, f"emulator-{port}", adb_port)
            print("Android starts…", flush=True)
            device.wait_for_start()
            yield device
        finally:
            done.set()
            guard.join()
            stop(running)
            subprocess.run([adb, "-P", str(adb_port), "kill-server"], capture_output=True)
            remove_folder(machines)


def emulator_port() -> int:
    """An even one, with the next one free too. Another adb looks for emulators below 5586."""
    for port in range(5600, 5680, 2):
        with socket.socket() as first, socket.socket() as second:
            with contextlib.suppress(OSError):
                first.bind(("127.0.0.1", port))
                second.bind(("127.0.0.1", port + 1))
                return port
    raise Stop("no port is free for the emulator")


def guard_memory(program: subprocess.Popen[bytes], done: threading.Event) -> None:
    """Without memory, the computer would stop other programs, and maybe itself."""
    while not done.wait(3):
        memory = free_memory_mb()
        if memory is not None and memory < LEAST_MEMORY_MB:
            print(f"only {memory} MB of memory are left: the emulator is stopped", flush=True)
            stop(program)
            _thread.interrupt_main()
            return


@contextlib.contextmanager
def plugged_tablet(serial: str) -> Iterator[Device]:
    adb = tool("platform-tools", "adb")
    if not serial:
        listed = subprocess.run([adb, "devices"], capture_output=True, text=True).stdout
        serials = re.findall(r"^(\S+)\tdevice$", listed, re.MULTILINE)
        if len(serials) != 1:
            raise Stop(f"{len(serials)} devices are plugged in: name one with `--device <serial>`")
        (serial,) = serials
    device = PluggedTablet(adb, serial, None)
    device.wait_for_start()
    if device.shell(f"pm path {APP}"):
        raise Stop("the tablet already has the app: a trial would remove it, with its settings")
    has_gestures = device.shell("settings get secure navigation_mode").strip() == "2"
    try:
        yield device
    finally:
        cleaning: list[Callable[[], object]] = [
            lambda: device.shell(f"dpm remove-active-admin {OWNER}"),
            lambda: device.adb("uninstall", APP),
            lambda: has_gestures and device.navigate_with("gestural"),
            device.disconnect,
            lambda: device.adb("forward", "--remove", f"tcp:{device.page_port}"),
        ]
        for clean in cleaning:
            # One without an answer does not stop the others.
            with contextlib.suppress(Stop):
                clean()


class Trial:
    def __init__(self, device: Device, server: Server) -> None:
        self.device = device
        self.server = server
        self.failures = 0

    def check(self, what: str, is_right: bool, detail: object = "") -> None:
        if is_right:
            print(f"  ok     {what}", flush=True)
            return
        print(f"  FAILED {what}: {detail}", flush=True)
        self.failures += 1
        name = f"{self.failures:02}-" + re.sub(r"\W+", "-", what.lower()).strip("-")[:60]
        self.device.save(name)

    def check_soon(self, what: str, get: Callable[[], object], seconds: float = 20) -> None:
        is_right = happens(get, seconds)
        front = "" if is_right else self.device.front()
        self.check(what, is_right, f"not after {seconds:.0f} s, with {front} in front")

    def check_kept(self, what: str) -> None:
        """The app is in front, with nothing over it and the page that `mark_page` saw."""
        kept = happens(self.device.is_kept, 10)
        same = kept and happens(lambda: self.device.page("window.isSame === true"), 10)
        front = f"{self.device.front()} is in front, maybe under something else"
        self.check(what, same, "another page" if kept else front)

    def mark_page(self) -> None:
        wait_for("the page shows", self.has_contact)
        self.device.page("void (window.isSame = true)")

    def run(self, names: list[str]) -> None:
        steps = {name: step for name, step in STEPS.items() if not names or name in names}
        # Until the first restart, the home button opens a second screen of the app.
        always = {"setup": Trial.set_up, "restart": Trial.try_restart}
        for name, step in {**always, **steps, "removal": Trial.remove}.items():
            print(name, flush=True)
            began = time.monotonic()
            try:
                step(self)
            except (Stop, OSError, http.client.HTTPException) as error:
                self.check(f"the step {name} ends", False, error)
                if name in always:
                    raise Stop(f"the other steps need the {name}") from None
            print(f"  {time.monotonic() - began:.0f} s", flush=True)

    # The steps.

    def set_up(self) -> None:
        """As docs/tablet.md says."""
        device = self.device
        answer = device.adb("install", "-t", "-g", APK, seconds=300)
        self.check("the app installs", "Success" in answer, answer)
        device.shell("settings put secure immersive_mode_confirmations confirmed")
        device.navigate_with("threebutton")

        def lock() -> bool:
            # Just after a start, Android can say that there are accounts.
            return "Success" in device.shell(f"dpm set-device-owner {OWNER}")

        self.check_soon("the app becomes the tablet's owner", lock, 120)
        device.connect(self.server.port)
        device.shell(f"am start -n {SCREEN}")
        wait_for("the address form shows", lambda: device.shows("address_form"))
        device.type_in("address", TABLET_ADDRESS)
        wait_for("the address form closes", self.save_address)
        has_form = "!!document.querySelector('#code')"
        wait_for("the pairing form shows", lambda: device.page(has_form), 120)
        code = json.loads(self.server.ask("POST", "/api/tablets/code"))["code"]
        typed = "document.querySelector('#code').value.replace(/\\W/g, '')"
        device.touch_page("#code")
        device.type(code, lambda: device.page(typed) == re.sub(r"\W", "", code))
        device.press(ENTER)
        self.check_soon("the code connects the tablet", self.has_contact, 60)
        self.check_soon("the tablet is locked on the page", device.is_kept)

    def save_address(self) -> bool:
        """The first keyboard of a slow tablet can come late, and take the touch."""
        if self.device.shows("address_form"):
            self.device.touch("save_address")
        return happens(lambda: not self.device.shows("address_form"), 5)

    def try_gestures(self) -> None:
        device = self.device
        self.mark_page()
        gestures: dict[str, Callable[[], object]] = {
            "the home button": lambda: device.press(HOME),
            "the app switcher": lambda: device.press(APP_SWITCHER),
            "the back button": lambda: device.press(BACK),
            "the assistant": lambda: device.press(ASSISTANT),
            "a swipe from the left edge": lambda: device.swipe((0.002, 0.5), (0.4, 0.5), 200),
            "a swipe from the top": lambda: device.swipe((0.5, 0), (0.5, 0.9), 300),
            "a swipe from the bottom": lambda: device.swipe((0.5, 0.999), (0.5, 0.2), 150),
            "a slow swipe from the bottom": lambda: device.swipe((0.5, 0.999), (0.5, 0.4), 1500),
            "a long touch": lambda: device.swipe((0.5, 0.4), (0.5, 0.4), 1500),
            "another app": lambda: device.shell("am start -a android.settings.SETTINGS"),
        }
        for name, act in gestures.items():
            act()
            time.sleep(1.5)
            self.check_kept(f"{name} does not leave the page")

    def try_buttons(self) -> None:
        self.mark_page()
        self.check_volume_buttons()
        self.check_power_button()
        self.device.shell("input keyevent --longpress 26")
        time.sleep(1.5)
        menu = self.device.shell("dumpsys window windows")
        self.check("a long press on the power button opens no menu", "GlobalActions" not in menu)
        self.check_awake("the screen is on after it")
        self.device.shell(f"input keycombination -t 1500 {POWER} {VOLUME_UP}")
        time.sleep(1.5)
        self.check_awake("the screen is on after power and volume up")
        self.check_kept("no button leaves the page")

    def check_volume_buttons(self) -> None:
        volumes = self.device.volumes()
        self.device.press(VOLUME_DOWN, VOLUME_DOWN, VOLUME_DOWN, MUTE, VOLUME_UP)
        time.sleep(1)
        after = self.device.volumes()
        self.check("the volume buttons do nothing", after == volumes, f"{volumes}, then {after}")

    def check_power_button(self) -> None:
        self.device.press(POWER)
        self.check_awake("the screen comes back after the power button")
        self.check_kept("the page is the same after the power button")

    def check_awake(self, what: str) -> None:
        # At once, the screen may not be off yet.
        time.sleep(1)
        self.check_soon(what, lambda: self.device.is_awake() and self.device.is_kept(), 15)

    def open_family_screen(self) -> None:
        def touch_corner() -> bool:
            self.touch_corner(7)
            return happens(lambda: self.device.shows("family"), 3)

        wait_for("seven touches open the family's screen", touch_corner, 40)

    def touch_corner(self, times: int) -> None:
        self.device.shell(f"for i in $(seq {times}); do input tap 40 40; done")

    def type_word(self) -> None:
        device = self.device
        device.touch("family_word")
        device.type(WORD, lambda: device.shows("family_choices"))

    def try_way_out(self) -> None:
        device = self.device
        self.mark_page()
        self.touch_corner(6)
        # The six touches are then too old to count.
        time.sleep(6)
        self.check("six touches do nothing", not device.shows("family"))
        self.open_family_screen()
        self.check("the choices wait for the word", not device.shows("family_choices"))
        device.type_in("family_word", "famile")
        self.check("another word shows nothing", not device.shows("family_choices"))
        device.touch("back_to_tablet")
        self.check("the family's screen closes", not device.shows("family"))
        self.leave_and_come_back()
        self.check_kept("the page is the same after the way out")

    def leave_and_come_back(self) -> None:
        device = self.device

        def is_outside() -> bool:
            return "settings" in device.front().lower() and not device.is_locked()

        self.open_family_screen()
        self.type_word()
        device.touch("android_settings")
        self.check_soon("Android's settings open", is_outside)
        # Android's lock screen could come over them.
        time.sleep(4)
        self.check("and they stay", is_outside(), device.front())
        device.press(HOME)
        self.check_soon("the home button locks the tablet again", device.is_kept)

    def try_address_form(self) -> None:
        device = self.device
        self.mark_page()
        self.open_family_screen()
        self.type_word()
        device.touch("change_address")
        self.check_soon("the address form opens", lambda: device.shows("address_form"))
        device.touch_page(".contact")
        time.sleep(2)
        self.check("a touch does not go through it", self.has_contact())
        device.touch("cancel_address")
        self.check_soon("it closes", lambda: not device.shows("address_form"))
        self.check_kept("the page is the same after it")

    def try_calls(self) -> None:
        device = self.device
        self.mark_page()
        device.turn_down()
        wait_for("the volume is low", lambda: device.volumes() == [1, 1])
        self.call()
        volumes = device.volumes()
        self.check("the call is at full volume", volumes == device.loudest(), volumes)
        self.server.ask("DELETE", f"/api/calls/{self.server.last_call()}")
        nobody = "ne répond pas"
        self.check_soon("the tablet says that nobody answers", lambda: nobody in self.title())
        device.touch_page(".call .end")
        self.check_soon("the button goes back to the page", self.has_contact)

        program = Browser.find()
        if not program:
            print("  no Chrome or Edge here: nobody answers a call", flush=True)
            return
        browser = Browser(program, self.server)
        with browser.running():
            self.call()
            browser.press("Répondre")
            self.check_soon("the call is answered", lambda: "Tu parles avec" in self.title(), 60)
            has_button = "!!document.querySelector('.call .end')"
            self.check("the tablet has no button to hang up", not device.page(has_button))
            self.allow_hang_up("Allowed")
            self.check_soon("the family can give it one", lambda: device.page(has_button))
            self.allow_hang_up("Hidden")
            self.check_soon("and take it back", lambda: not device.page(has_button))
            browser.press("Voir la personne")
            width = "document.querySelector('.call-card video')?.videoWidth > 0"
            self.check_soon("the family sees the tablet's camera", lambda: browser.ask(width), 60)
            self.check_volume_buttons()
            self.check_power_button()
            now = "document.querySelector('.call-card video')?.currentTime"
            before = browser.ask(now) or 0
            self.check_soon("the picture still moves", lambda: (browser.ask(now) or 0) > before)
            browser.press("Raccrocher")
            self.check_soon("the page comes back after the call", self.has_contact)

    def allow_hang_up(self, choice: str) -> None:
        settings = json.loads(self.server.ask("GET", "/api/settings"))
        self.server.ask("PUT", "/api/settings", settings | {"tablet_hang_up": choice})

    def title(self) -> str:
        return self.device.page("document.querySelector('h1')?.textContent ?? ''")

    def has_contact(self) -> bool:
        return self.device.page("!!document.querySelector('.contact')")

    def reaches_server(self) -> bool:
        return self.device.page("fetch('/api/tablet/state').then(answer => answer.ok, () => false)")

    def call(self) -> None:
        before = self.server.last_call()
        self.device.touch_page(".contact")
        self.check_soon("a touch calls the family", lambda: self.server.last_call() > before, 60)

    def try_proxy_error(self) -> None:
        """While the server is replaced, the proxy in front of it answers with an error."""

        class Refusal(http.server.BaseHTTPRequestHandler):
            def do_GET(self) -> None:
                self.send_response(502)
                self.send_header("Content-Length", "0")
                self.end_headers()

            def log_message(self, *_: object) -> None:
                pass

        device = self.device
        wait_for("the page shows", self.has_contact)
        with http.server.ThreadingHTTPServer(("127.0.0.1", 0), Refusal) as proxy:
            threading.Thread(target=proxy.serve_forever, daemon=True).start()
            device.connect(proxy.server_port)
            device.stop_app()
            self.check_soon("the kept page shows behind an error 502", self.has_contact, 60)
            proxy.shutdown()
        device.connect(self.server.port)
        self.check_soon("the page reaches the server again", self.reaches_server, 60)

    def try_restart(self) -> None:
        device = self.device
        wait_for("the page shows", self.has_contact)
        device.disconnect()
        device.restart()
        self.check_soon("the tablet is locked on the app after a restart", device.is_kept, 120)
        self.check_soon("the kept page shows without the server", self.has_contact, 120)
        started = device.shell("logcat -d -b events | grep wm_create_activity")
        is_alone = "launcher" not in started.lower()
        self.check("Android's own home screen never started", is_alone, started)
        windows = device.shell("dumpsys window windows")
        self.check("nothing covers the page", "ImmersiveModeConfirmation" not in windows)

        self.server.ask("PUT", "/api/contacts/1", {"name": "Camille", "member": 1})
        device.connect(self.server.port)
        new_name = "document.querySelector('.contact').textContent.includes('Camille')"
        self.check_soon("the page then follows the server", lambda: device.page(new_name), 120)
        # Only the first time after a restart, Android's lock screen can come back.
        self.leave_and_come_back()

    def try_update(self) -> None:
        device = self.device
        answer = device.adb("install", "-t", "-r", APK, seconds=300)
        self.check("the update installs", "Success" in answer, answer)
        self.check_soon("the tablet is locked on the app after an update", device.is_kept, 60)
        self.check_soon("the tablet is still connected", self.reaches_server, 60)

    def remove(self) -> None:
        device = self.device
        self.open_family_screen()
        self.type_word()
        device.touch("remove_lock")
        device.touch("button1")
        self.check_soon("the tablet is an ordinary one again", lambda: not device.is_locked())
        self.check("the app is no longer the owner", APP not in device.shell("dpm list-owners"))
        answer = device.adb("uninstall", APP)
        self.check("the app uninstalls", "Success" in answer, answer)


STEPS: dict[str, Callable[[Trial], None]] = {
    "gestures": Trial.try_gestures,
    "buttons": Trial.try_buttons,
    "way-out": Trial.try_way_out,
    "address-form": Trial.try_address_form,
    "calls": Trial.try_calls,
    "proxy-error": Trial.try_proxy_error,
    "update": Trial.try_update,
}


def main() -> int:
    parser = argparse.ArgumentParser(
        prog="just try-tablet-app", description="Tries the tablet's app."
    )
    parser.add_argument("steps", nargs="*", metavar="step", help=f"only these: {', '.join(STEPS)}")
    parser.add_argument(
        "--device",
        nargs="?",
        const="",
        metavar="serial",
        help="use a tablet plugged in, without the app and without any account",
    )
    options = parser.parse_args()
    if unknown := set(options.steps) - STEPS.keys():
        parser.error(f"no such step: {', '.join(sorted(unknown))}")
    # Otherwise a stopped trial would leave the emulator running.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))

    WORK.mkdir(parents=True, exist_ok=True)
    remove_folder(FAILURES)
    FAILURES.mkdir()
    server = Server()
    place = emulator() if options.device is None else plugged_tablet(options.device)
    began = time.monotonic()
    try:
        with server.running(), place as device:
            trial = Trial(device, server)
            trial.run(options.steps)
    except Stop as error:
        print(f"stopped: {error}", file=sys.stderr)
        return 1
    except KeyboardInterrupt:
        print("stopped", file=sys.stderr)
        return 1
    minutes = (time.monotonic() - began) / 60
    if trial.failures:
        print(f"{trial.failures} failed in {minutes:.0f} min: see {FAILURES.relative_to(ROOT)}")
        return 1
    print(f"all well, in {minutes:.0f} min")
    return 0


if __name__ == "__main__":
    sys.exit(main())
