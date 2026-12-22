/// Application state.
#[derive(Default)]
pub struct App {
    pub counter: i32,
    pub input: String,
    pub submitted: Vec<String>,
}