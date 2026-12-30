use std::panic;
use std::thread;

use hudhook::Hudhook;
use hudhook::hooks::dx12::ImguiDx12Hooks;

use crate::log;
use crate::overlay::Overlay;

pub fn install_hooks_in_background() {
    // Let Ultimate ASI Loader return while we initialize DirectX hooks.
    let worker = thread::Builder::new()
        .name("p3r-overlay".into())
        .spawn(install_hooks);

    if let Err(error) = worker {
        log::write(format_args!("Could not start overlay thread: {error}"));
    }
}

fn install_hooks() {
    // The hudhook! macro would create a second entry point (DllMain).
    let result = panic::catch_unwind(|| {
        Hudhook::builder()
            .with::<ImguiDx12Hooks>(Overlay::new())
            .build()
            .apply()
    });

    match result {
        Ok(Ok(())) => log::write("DX12 hooks installed"),
        Ok(Err(error)) => log::write(format_args!("DX12 hook installation failed: {error:?}")),
        Err(_) => log::write("DX12 hook installation panicked"),
    }
}
