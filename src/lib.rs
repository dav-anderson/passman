use ramp::prism;

mod passwords;

use chk::{ RootInfo, ChkTheme, Context, Color, Theme };
use pelican_ui::interface::navigation::RootInfo as PelicanRootInfo;
use pelican_ui::theme::Icons;

chk::run! {[], |ctx: &mut Context| Orange::new(ctx) }

pub struct Orange;

impl Orange {
    pub fn new(_ctx: &mut Context) -> Self {
        Orange
    }
}

impl chk::App for Orange {
    fn roots(&self, _ctx: &mut Context, theme: &Theme) -> Vec<RootInfo> {
        let passwords_page = passwords::PasswordsPage::new(theme);
        vec![
            RootInfo(PelicanRootInfo::icon(Icons::Credential, "Passwords", passwords_page))
        ]
    }

    fn theme(&self) -> ChkTheme {ChkTheme::Dark(Color::from_hex("#eb343a", 255))}
}