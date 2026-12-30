//! Read-only access to the current process. Never borrow game-owned memory.

use hudhook::windows::Win32::System::Diagnostics::Debug::ReadProcessMemory;
use hudhook::windows::Win32::System::LibraryLoader::GetModuleHandleW;
use hudhook::windows::Win32::System::Threading::GetCurrentProcess;

pub fn executable_base_address() -> Option<usize> {
    // SAFETY: A null name requests the current executable's borrowed handle.
    let module = unsafe { GetModuleHandleW(None) }.ok()?;
    Some(module.0 as usize)
}

pub fn read_pointer(address: usize) -> Option<usize> {
    let value = usize::from_le_bytes(read_bytes(address)?);
    let user_addresses = 0x10000..=isize::MAX as usize;

    (value.is_multiple_of(size_of::<usize>()) && user_addresses.contains(&value)).then_some(value)
}

pub fn read_bytes<const N: usize>(address: usize) -> Option<[u8; N]> {
    let mut bytes = [0; N];
    let mut copied = 0;

    // SAFETY: Windows checks the source in this process. The destination owns
    // N writable bytes and the count is valid for this synchronous call.
    unsafe {
        ReadProcessMemory(
            GetCurrentProcess(),
            address as *const _,
            bytes.as_mut_ptr().cast(),
            N,
            Some(&mut copied),
        )
    }
    .ok()?;

    (copied == N).then_some(bytes)
}
