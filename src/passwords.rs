use ramp::prism;
use pelican_ui::{Context, Callback};
use pelican_ui::theme::{Theme, Icons};
use pelican_ui::interface::general::{Header, Content, Page as PelicanPage};
use pelican_ui::navigation::AppPage;
use pelican_ui::components::list_item::{ListItem, ListItemGroup, ListItemInfoLeft};
use pelican_ui::drawable::{Component, Drawable, SizedTree};
use pelican_ui::event::{OnEvent, Event};
use pelican_ui::layout::{Stack, Offset, Area};
use pelican_ui::utils::TitleSubtitle;

const MASK: &str = "••••••••";

#[derive(Debug, Clone, PartialEq)]
struct ToggleMaskEvent;
impl Event for ToggleMaskEvent {
    fn pass(self: Box<Self>, _ctx: &mut Context, children: &[Area]) -> Vec<Option<Box<dyn Event>>> {
        children.iter().map(|_| Some(self.clone() as Box<dyn Event>)).collect()
    }
}

#[derive(Debug, Component, Clone)]
pub struct PasswordsPage(Stack, PelicanPage, #[skip] Theme, #[skip] Vec<(String, String, String)>, #[skip] bool);

impl OnEvent for PasswordsPage {
    fn on_event(&mut self, _ctx: &mut Context, _sized: &SizedTree, event: Box<dyn Event>) -> Vec<Box<dyn Event>> {
        if event.downcast_ref::<ToggleMaskEvent>().is_some() {
            self.4 = !self.4;
            self.1 = Self::build_page(&self.2, &self.3, self.4);
        }
        vec![event]
    }
}

impl AppPage for PasswordsPage {}

impl PasswordsPage {
    pub fn new(theme: &Theme) -> Box<dyn AppPage> {
        let entries = vec![
            ("Email".to_string(), "myemail@website.com".to_string(), "mypassword123".to_string()),
            ("GitHub".to_string(), "devuser@github.com".to_string(), "hunter2!".to_string()),
            ("Bank".to_string(), "johndoe".to_string(), "correcthorsebatterystaple".to_string()),
        ];

        let masked = true;
        let page = Self::build_page(theme, &entries, masked);
        Box::new(PasswordsPage(Stack::default(), page, theme.clone(), entries, masked))
    }

    fn build_page(theme: &Theme, entries: &[(String, String, String)], masked: bool) -> PelicanPage {
        let items = entries.iter().map(|(name, username, password)| {
            let password = password.clone();
            let shown = if masked { MASK.to_string() } else { password.clone() };
            ListItem::new(
                theme,
                None,
                ListItemInfoLeft::new(name, Some(username), None, None),
                Some(TitleSubtitle::new(&shown, None)),
                None,
                Some(Icons::Copy),
                move |ctx: &mut Context, _theme: &Theme| {
                    //tap copies the password to the clipboard
                    ctx.set_clipboard(password.clone());
                },
            )
        }).collect::<Vec<ListItem>>();

        let group = ListItemGroup::new(theme, None, items, false);
        let toggle_icon = if masked { Icons::Unchecked } else { Icons::Checkmark };
        let toggle: Box<dyn Callback> = Box::new(move |ctx: &mut Context, _theme: &Theme| {
            ctx.emit(ToggleMaskEvent);
        });
        let header = Header::home(theme, "Passwords", Some((toggle_icon, toggle)));
        let content = Content::new(Offset::Start, vec![Box::new(group) as Box<dyn Drawable>], Box::new(|_, _| true));
        PelicanPage::new(header, content, None)
    }
}
