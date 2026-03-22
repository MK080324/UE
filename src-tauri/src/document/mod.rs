pub mod buffer;
pub mod history;
pub mod loader;
pub mod saver;
pub mod swap;

pub use buffer::DocumentBuffer;
pub use loader::{load_file, LoadedDocument};
pub use saver::save_file;
