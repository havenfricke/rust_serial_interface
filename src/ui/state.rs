/// Application state.
/// This is the app-wide ViewModel. All values that track the application's state live here.
#[derive(Default)]
pub struct AppState {
    pub counter: i32,
    pub input: String,
    pub submitted: Vec<String>,
}