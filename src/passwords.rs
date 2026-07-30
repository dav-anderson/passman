use chk::{Page, PageBuilder, PageType, Context, Theme, Root, Display, ListItem, Flow, Form, FormItem, FormComplete, FormSubmit, FormValidState, State, Success, Action, ActionItem, Bumper, Offset, Icons};

use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, PartialEq)]
pub struct PasswordEntry {
    pub name: String,
    pub username: String,
    pub password: String,
}

pub struct PasswordsHome;
impl PasswordsHome {
    pub fn new(store: Arc<Mutex<Vec<PasswordEntry>>>) -> Root {
        let seen = store.lock().unwrap().clone();
        Root::custom(Page::Refreshing(Box::new(PasswordsBuilder { store, seen })))
    }
}

#[derive(Debug, Clone)]
struct PasswordsBuilder {
    store: Arc<Mutex<Vec<PasswordEntry>>>,
    seen: Vec<PasswordEntry>,
}

impl PageBuilder for PasswordsBuilder {
    //Listener that runs on every tick and triggers a rebuild in the event of stale state
    fn poll(&mut self, _ctx: &mut Context) -> bool {
        let current = self.store.lock().unwrap().clone();
        let changed = current != self.seen;
        if changed { self.seen = current; }
        changed
    }

    fn build(&mut self, _ctx: &mut Context, _theme: &Theme) -> PageType {
        let entries = self.store.lock().unwrap().clone();
        let items = entries.iter().enumerate()
            .map(|(i, e)| {
                let flow = Flow::new(vec![ViewPassword::new(self.store.clone(), i)]);
                ListItem::plain(&e.name, &e.username, None, Some(flow))
            })
            .collect::<Vec<ListItem>>();

        let store = self.store.clone();
        let add_password = Box::new(move |_ctx: &mut Context, theme: &Theme| {
            Flow::from_form(AddPasswordForm::new(theme, &store))
        });

        PageType::root(
            "Passwords",
            vec![],
            vec![Display::list(None, items, Some("No saved passwords yet.\nTap Add to create one."))],
            None,
            Some(("Add".into(), add_password)),
            None,
        )
    }
}

pub struct ViewPassword;
impl ViewPassword {
    pub fn new(store: Arc<Mutex<Vec<PasswordEntry>>>, index: usize) -> Page {
        let seen = store.lock().unwrap()[index].clone();
        Page::Refreshing(Box::new(ViewPasswordBuilder { store, index, seen }))
    }

    // Single-field edit flow
    fn edit_field_flow(
        theme: &Theme,
        label: &str,
        current: &str,
        store: Arc<Mutex<Vec<PasswordEntry>>>,
        index: usize,
        set: fn(&mut PasswordEntry, String),
    ) -> Flow {
        let closure = Box::new(move |_ctx: &mut Context, objects: &Vec<State>| {
            if let Some(State::Text(value)) = objects.first() {
                if let Some(e) = store.lock().unwrap().get_mut(index) { set(e, value.clone()); }
            }
            FormComplete::None
        }) as Box<dyn FormSubmit>;

        let not_empty = |_ctx: &mut Context, a: String| {
            match a.is_empty() { true => FormValidState::Invalid, false => FormValidState::Valid }
        };

        let label_owned = label.to_string();
        let success = move |_objects: Vec<State>| (Icons::Checkmark, format!("{} updated", label_owned));

        let form = Form::flow(theme, vec![
            FormItem::text_with_preset(label, current, None, not_empty),
        ], None, Some(Success::new("Saved", success)), closure);

        Flow::from_form(form)
    }
}

#[derive(Debug, Clone)]
struct ViewPasswordBuilder {
    store: Arc<Mutex<Vec<PasswordEntry>>>,
    index: usize,
    seen: PasswordEntry,
}

impl PageBuilder for ViewPasswordBuilder {
    //Listener that runs on every tick and triggers a rebuild in the event of stale state
    fn poll(&mut self, _ctx: &mut Context) -> bool {
        let current = self.store.lock().unwrap()[self.index].clone();
        let changed = current != self.seen;
        if changed { self.seen = current; }
        changed
    }

    fn build(&mut self, _ctx: &mut Context, theme: &Theme) -> PageType {
        let entry = self.store.lock().unwrap()[self.index].clone();

        let edit_name = ViewPassword::edit_field_flow(theme, "Name", &entry.name, self.store.clone(), self.index,
            |e, v| e.name = v);
        let edit_username = ViewPassword::edit_field_flow(theme, "Username", &entry.username, self.store.clone(), self.index,
            |e, v| e.username = v);
        let edit_password = ViewPassword::edit_field_flow(theme, "Password", &entry.password, self.store.clone(), self.index,
            |e, v| e.password = v);

        PageType::display(
            &entry.name,
            vec![
                Display::cta("Name", None, &entry.name, vec![
                    ActionItem::new(Action::flow(edit_name), "Edit", Icons::Edit),
                ]),
                Display::cta("Username", None, &entry.username, vec![
                    ActionItem::new(Action::flow(edit_username), "Edit", Icons::Edit),
                    ActionItem::new_with_active(Action::copy(&entry.username), "Copy Username", "Copied", Icons::Copy),
                ]),
                Display::cta("Password", None, &entry.password, vec![
                    ActionItem::new(Action::flow(edit_password), "Edit", Icons::Edit),
                    ActionItem::new_with_active(Action::copy(&entry.password), "Copy Password", "Copied", Icons::Copy),
                ]),
            ],
            None,
            Bumper::None,
            Offset::Start,
        )
    }
}

pub struct AddPasswordForm;
impl AddPasswordForm {
    pub fn new(theme: &Theme, store: &Arc<Mutex<Vec<PasswordEntry>>>) -> Form {
        let store = store.clone();

        let closure = Box::new(move |_ctx: &mut Context, objects: &Vec<State>| {
            let State::Text(name) = objects[0].clone() else { panic!("No Name"); };
            let State::Text(username) = objects[1].clone() else { panic!("No Username"); };
            let State::Text(password) = objects[2].clone() else { panic!("No Password"); };

            store.lock().unwrap().push(PasswordEntry { name, username, password });

            FormComplete::None
        }) as Box<dyn FormSubmit>;

        let success = |_objects: Vec<State>| (Icons::Credential, "Password saved".to_string());

        let not_empty = |_ctx: &mut Context, a: String| {
            match a.is_empty() { true => FormValidState::Invalid, false => FormValidState::Valid }
        };

        Form::flow(theme, vec![
            FormItem::text("Name", None, not_empty),
            FormItem::text("Username", Some(vec![
                ("Paste clipboard".to_string(), Some("Pasted".to_string()), Icons::Paste, Action::Paste),
            ]), not_empty),
            FormItem::text("Password", Some(vec![
                ("Paste clipboard".to_string(), Some("Pasted".to_string()), Icons::Paste, Action::Paste),
            ]), not_empty),
        ], None, Some(Success::new("Password Added", success)), closure)
    }
}
