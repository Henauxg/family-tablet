/// What the page is open on, as far as calls go.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Device {
    Android,
    Iphone,
    /// A computer, and what looks like one.
    Computer,
}

impl Device {
    pub fn current() -> Self {
        let agent = web_sys::window().and_then(|window| window.navigator().user_agent().ok());
        Self::from_user_agent(&agent.unwrap_or_default())
    }

    /// Only Android has the app, which is the last step.
    pub fn invitation_steps(self) -> usize {
        match self {
            Self::Android => 3,
            Self::Iphone | Self::Computer => 2,
        }
    }

    fn from_user_agent(agent: &str) -> Self {
        if agent.contains("Android") {
            Self::Android
        } else if ["iPhone", "iPad", "iPod"]
            .iter()
            .any(|name| agent.contains(name))
        {
            Self::Iphone
        } else {
            Self::Computer
        }
    }
}
