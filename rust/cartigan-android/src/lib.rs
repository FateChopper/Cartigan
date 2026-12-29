//! Connects the Android activity to the shared Rust code.
//!
//! Java owns the windows, the folder permissions and the intents. Everything else is Rust. The
//! functions here are the whole surface between the two, declared in `Native.java`.

pub mod files;
pub mod tree;

#[cfg(target_os = "android")]
mod bridge;

#[cfg(test)]
mod tests {
    /// A second window that only gives up the buttons stands over every keyboard on its screen.
    #[test]
    fn every_second_window_belongs_under_the_keyboards() {
        let folder = concat!(env!("CARGO_MANIFEST_DIR"), "/java/dev/thor/cartigan");
        let mut windows = 0;
        for file in std::fs::read_dir(folder).unwrap() {
            let code = std::fs::read_to_string(file.unwrap().path()).unwrap();
            // The one in `Twin.java` is on a screen that nobody sees.
            for window in code.split("new Presentation(this, ").skip(1) {
                let before = window.split(".show()").next().unwrap();
                assert!(before.contains("Displays.underKeyboards("), "{before}");
                windows += 1;
            }
        }
        assert_eq!(windows, 3);
    }
}
