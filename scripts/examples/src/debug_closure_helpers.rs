use std::fmt;

pub struct Credentials {
    pub account_id: u32,
    pub secret_token: String,
    pub scopes: Vec<String>,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field_with("account_id", |f| write!(f, "{:#010x}", self.account_id))
            .field_with("secret_token", |f| {
                write!(f, "<redacted:{}B>", self.secret_token.len())
            })
            .field_with("scopes", |f| {
                let mut list = f.debug_list();
                for scope in &self.scopes {
                    list.entry_with(|f| f.write_str(scope));
                }
                list.finish()
            })
            .finish()
    }
}
