use ramp::prism;

mod passwords;
use passwords::PasswordEntry;

use chk::{ RootInfo, ChkTheme, Context, Color, Icons, Theme };

use std::sync::{Arc, Mutex};

chk::run! {[], |ctx: &mut Context| Orange::new(ctx) }

pub struct Orange {
    passwords: Arc<Mutex<Vec<PasswordEntry>>>,
}

impl Orange {
    pub fn new(_ctx: &mut Context) -> Self {
        Orange {
            passwords: Arc::new(Mutex::new(vec![])),
        }
    }
}

impl chk::App for Orange {
    fn roots(&self, ctx: &mut Context, theme: &Theme) -> Vec<RootInfo> {
        let passwords_home = passwords::PasswordsHome::new(self.passwords.clone());
        vec![
            RootInfo::icon(ctx, theme, Icons::Credential, "Passwords", passwords_home)
        ]
    }

    fn theme(&self) -> ChkTheme {ChkTheme::Dark(Color::from_hex("#eb343a", 255))}
}