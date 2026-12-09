use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct MenuItem {
    pub url: String,
    pub name: String,
    pub is_active: bool,
    pub children: Vec<Self>,
}

#[must_use]
pub fn build_menu(path: &str, logged_in: bool) -> Vec<MenuItem> {
    let current = normalize(path);
    let mut items = vec![item("/", "首頁", current == "/")];

    if logged_in {
        items.push(item("/dashboard", "儀表板", current == "/dashboard"));
        items.push(item_children(
            "/1",
            "測試",
            current == "/1",
            &vec![item("/2", "測試2", current == "/2")],
        ));
        items.push(item("/logout", "登出", false));
    } else {
        items.push(item("/login", "登入", current == "/login"));
        items.push(item("/register", "註冊", current == "/register"));
    }

    items
}

fn item(url: &str, name: &str, is_active: bool) -> MenuItem {
    MenuItem {
        url: url.to_owned(),
        name: name.to_owned(),
        is_active,
        children: Vec::new(),
    }
}

fn item_children(url: &str, name: &str, is_active: bool, child: &Vec<MenuItem>) -> MenuItem {
    MenuItem {
        url: url.to_owned(),
        name: name.to_owned(),
        is_active,
        children: child.to_owned(),
    }
}

fn normalize(path: &str) -> &str {
    let trimmed = path.split(['?', '#']).next().unwrap_or_default().trim_end_matches('/');
    if trimmed.is_empty() { "/" } else { trimmed }
}
