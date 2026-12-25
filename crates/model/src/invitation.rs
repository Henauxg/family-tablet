use serde::{Deserialize, Serialize};

use crate::access::Member;
use crate::password::NewPassword;

/// The code in an invitation's link. It has no `Debug`, as `Credentials`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitationCode {
    pub code: String,
}

/// Who an invitation is for.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    pub name: String,
}

/// Uses up an invitation. It has no `Debug`, as `Credentials`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InvitationAnswer {
    pub code: String,
    pub password: NewPassword,
}

/// What an invitation gave.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Welcome {
    pub member: Member,
    pub contact: InvitedContact,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InvitedContact {
    NotAsked,
    OnTablet,
    /// Others took the last place since the invitation.
    NoPlaceLeft,
}

/// Opens the phone app as the member who is signed in. It has no `Debug`, as `Credentials`.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SignInCode {
    pub code: String,
}

impl SignInCode {
    /// What the phone app reads: see `AppLink.kt`. The origin is such as `https://famille.example`.
    pub fn app_link(&self, origin: &str) -> String {
        format!("familytablet:{origin}#{}", self.code)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_link_is_the_one_that_the_app_reads() {
        let code = SignInCode {
            code: "0123".to_owned(),
        };
        assert_eq!(
            code.app_link("https://famille.example"),
            "familytablet:https://famille.example#0123"
        );
    }
}
