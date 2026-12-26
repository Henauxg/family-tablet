# Ideas

This page keeps the research on what the project may do one day. Nothing here is planned.

## Call real phones, with Twilio

The tablet calls the back-end's pages, so a contact needs an account and an internet connection. Through [Twilio](https://www.twilio.com), the tablet could also ring any phone. This would reach a contact who has no account, or whose pages do not answer within about 20 seconds.

The code had this feature up to commit `5940610`. It was tested against Twilio with a made-up account, and never with a real call. In that commit, read:

- `crates/server/src/twilio.rs` and `crates/server/src/routes/phone_calls.rs`
- `crates/tablet/src/phone.rs` and `crates/tablet/assets/twilio/`
- `PhoneNumber` in `crates/model/src/contact.rs`

### How it worked

1. The server told the tablet's page to use the phone. The page asked for a token, which the server signed with an API key. It let this tablet place calls for two hours, through the family's Twilio application only.
2. The page opened the call with Twilio's JavaScript SDK (`@twilio/voice-sdk` 2.19.2), and gave the contact's ID.
3. Twilio asked the server, at `/api/twilio/voice`, which number to dial. The server checked Twilio's signature, the tablet and the contact, and answered with the number.

So the page never knew a number and could not call another one, and a removed tablet could not call at all.

What to keep in mind:

- The server gave the SDK's file itself, as the pages load no script from another site. The tablet's page then needs a content policy that allows `https://eventgw.twilio.com`, `https://sdk.twilio.com` and `wss://voice-js.roaming.twilio.com`.
- Twilio's request comes from another site, so its signature replaces the check of the origin.
- With `answerOnBridge`, the tablet hears the call as answered only once it is. `timeout` stopped the ringing after 45 seconds, and `timeLimit` a forgotten call after an hour.
- French special numbers, in 08 or with four digits, were refused as contacts: they can cost several euros.

### What it costs

In US dollars, for calls from Twilio to France, from [Twilio's price list](https://www.twilio.com/en-us/voice/pricing/fr):

| item | price |
| --- | --- |
| a French number | 1.35 a month |
| to a landline | 0.0187 a minute |
| to a mobile, showing a European number | 0.0404 a minute |
| to a mobile, showing another number | 0.1603 a minute |
| the tablet's side of the call | 0.0040 a minute |

Two hours a month to mobiles, showing a French number, cost about 6.70 dollars. This is 120 minutes at 0.0444 dollars, and the price of the number.

### Set it up

These steps open a Twilio account and connect the server to it. Prices and menus were checked in December 2026, and Twilio can change both.

At the end, `.env` holds seven values:

| variable | comes from |
| --- | --- |
| `FAMILY_TABLET_PUBLIC_URL` | step 1 |
| `FAMILY_TABLET_TWILIO_ACCOUNT_SID` | step 2 |
| `FAMILY_TABLET_TWILIO_AUTH_TOKEN` | step 2 |
| `FAMILY_TABLET_TWILIO_CALLER_ID` | step 4 |
| `FAMILY_TABLET_TWILIO_API_KEY_SID` | step 5 |
| `FAMILY_TABLET_TWILIO_API_KEY_SECRET` | step 5 |
| `FAMILY_TABLET_TWILIO_APP_SID` | step 6 |

#### 1. Give the server a public HTTPS address

Twilio must reach the server, and browsers give the microphone to HTTPS pages only.

- **On the hosting:** put the server behind a reverse proxy with HTTPS, which passes the `Host` header on unchanged. `FAMILY_TABLET_PUBLIC_URL` is that address, such as `https://famille.example`.
- **For a first test from a computer:** start the server with `just run`, and `just tunnel` in another terminal. It prints an address in `trycloudflare.com`, which changes each time. After each change, write the new address in `.env` and in the application of step 6. Anyone with the address reaches the sign-in page while the tunnel runs.

#### 2. Open the account

1. Sign up at [twilio.com](https://www.twilio.com/try-twilio), with a French mobile number for the verification.
2. Turn on two-factor authentication: this account spends money.
3. Upgrade the account with the "Upgrade" button. A trial account cannot make these calls, because it refuses `<Dial><Number>`, which connects a browser to a phone.
4. Load the smallest amount that Twilio offers.
5. Copy the **Account SID** (`AC…`) and the **Auth Token** from the console's home page.

#### 3. Limit what can be spent

Do this before going further.

1. **Turn automatic recharge off**, in the billing pages. Twilio turns it on for an upgraded account, and then charges the card again each time the balance falls under 10 dollars. Without it, the balance is the most that can be lost. At zero, calls stop until the account is refilled, while the number's rent goes on.
2. **Allow calls to France only**, under Voice > Settings > Geo permissions. Tick France's low-risk numbers and nothing else, unless a contact lives abroad.
3. Turn on the e-mail that warns of a low balance, in the billing pages.

The server also stops each call after an hour, and refuses French special numbers.

#### 4. Choose the number that contacts see

**Buy a French number**, under Phone Numbers > Buy a number: country France, type Local, with Voice. The family can save it under the grandparent's name, so they know who calls. France asks for an identity document and a proof of address in France. Approval can take a few days.

`FAMILY_TABLET_TWILIO_CALLER_ID` is this number, such as `+33123456789`.

Twilio can also show a number that you already own, once verified under "Verified Caller IDs". It is free, but Twilio is not its operator. Since January 2026, French operators [hide a French mobile number](https://www.arcep.fr/actualites/actualites-et-communiques/detail/n/protection-des-consommateurs-290126.html) that comes from abroad without authentication, and can cut the call for a landline number. Use it only for a first test, while the bought number waits for approval.

Nobody answers when a contact calls the bought number back, as the tablet does not receive calls. To send these calls to someone in the family, set the number's "A call comes in" to a [TwiML Bin](https://www.twilio.com/docs/serverless/twiml-bins) that holds `<Response><Dial>+33…</Dial></Response>`. Twilio then bills them too.

#### 5. Create an API key

Under Settings > Account settings > API keys & auth tokens, create a key of type **Standard**. A Restricted key cannot sign the tokens that the tablet needs.

Copy its **SID** (`SK…`) and its **secret**, which Twilio shows only once.

#### 6. Create the application

Under [Voice > Manage > TwiML Apps](https://console.twilio.com/?frameUrl=/console/voice/twiml/apps), create an application:

- **Friendly name:** Family tablet
- **Voice request URL:** `<FAMILY_TABLET_PUBLIC_URL>/api/twilio/voice`, with the method **HTTP POST**

Copy its **SID** (`AP…`).

#### 7. Connect the server

1. Copy `.env.example` to `.env`, and fill in the seven values. Git ignores `.env`: never commit it, and never send it in a message.
2. On a computer, `just serve` reads `.env`. On the hosting, give the server the same variables, in a file that only its user can read.
3. Start the server again. It stops at once if a value is missing or looks wrong, and says which one.

Contacts can then have a phone number in the back-end.

#### 8. Place a first call

1. In the back-end, add yourself under "Contacts", with your phone number and no account.
2. On the tablet, open the page over HTTPS and connect it with a code. The browser asks for the microphone: allow it, for every visit. If the tablet was already connected, the question comes at the first call.
3. Touch the contact. Your phone rings and shows the number of step 4.
4. Check these:
   - the tablet says that you talk only once you pick up
   - both sides hear each other, from where the tablet's user sits
   - hanging up on either side ends the call on both
   - without an answer, the tablet says so after 45 seconds, or your voicemail picks up first

#### When a call does not work

The server's log and Twilio's [error log](https://console.twilio.com/us1/monitor/logs/debugger) say why.

| sign | cause |
| --- | --- |
| "The call didn't work" at once | the microphone is refused, or the key, its secret or the Account SID is wrong (error 20101) |
| the server logs "Twilio did not sign it" | the Auth Token is wrong, or `FAMILY_TABLET_PUBLIC_URL` is not exactly the address in the application |
| Twilio's error 11200 | Twilio cannot reach the server: check the address of step 6 |
| Twilio's error 21215 or 13227 | the country is not allowed: step 3 |
| "… isn't answering" at once | the operator refused the call: check the caller ID of step 4 |

#### If a secret leaks

In the console, delete the API key, and create a new Auth Token. Then do step 7 again. A stolen tablet is removed with **Disconnect**, under **Settings** in the back-end, and can then no longer call.
