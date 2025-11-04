#[derive(Clone, Copy, PartialEq, Eq)]
pub enum View {
    BlackHole,
    Research,
    Chemistry,
    Upgrades,
    GalaxyMap,
}

pub struct MenuItem {
    pub label: &'static str,
    pub view: View,
}
