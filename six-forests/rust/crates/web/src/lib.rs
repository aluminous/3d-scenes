//! The page. Only a browser can run it.
#[cfg(target_arch = "wasm32")]
#[path = "shell.rs"] // or it would look for its parts in another folder
mod shell;
