//! The page. Only a browser can run it, but how it keeps up with the machine can be tested anywhere.
#[cfg(any(target_arch = "wasm32", test))]
mod pace;
#[cfg(target_arch = "wasm32")]
#[path = "shell.rs"] // or it would look for its parts in another folder
mod shell;
