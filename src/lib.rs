use ramp::prism;

use chk::{ RootInfo, ChkTheme, Context, Color, Theme };

chk::run! {[], |ctx: &mut Context| Orange::new(ctx) }

pub struct Orange;

impl Orange {
    pub fn new(_ctx: &mut Context) -> Self {
        Orange
    }
}

impl chk::App for Orange {
    fn roots(&self, _ctx: &mut Context, _theme: &Theme) -> Vec<RootInfo> {
        vec![]
    }

    fn theme(&self) -> ChkTheme {ChkTheme::Dark(Color::from_hex("#eb343a", 255))}
}