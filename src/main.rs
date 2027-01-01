// forge-thin-shell: the app is JSON; the library boots it.
fn main() {
  forge::platform::set_launcher_icon(include_bytes!("../packaging/taskflow.png"));
  forge::start("com.tcs.taskflow").expect("forge app failed");
}
