#[cfg(target_os = "windows")]
pub fn inject_dll_windows(process_id: u32, dll_path: &str) {
    use std::ffi::CString;
    use std::ptr::null_mut;
    use winapi::um::processthreadsapi::{OpenProcess, CreateRemoteThread};
    use winapi::um::memoryapi::VirtualAllocEx;
    use winapi::um::handleapi::CloseHandle;
    use winapi::um::libloaderapi::GetModuleHandleA;
    use winapi::um::winnt::{MEM_COMMIT, PAGE_READWRITE, PROCESS_ALL_ACCESS};
    use winapi::um::libloaderapi::GetProcAddress;
    use winapi::um::memoryapi::WriteProcessMemory;

    unsafe {
        let process_handle = OpenProcess(PROCESS_ALL_ACCESS, 0, process_id);

        if process_handle.is_null() {
            println!("Failed to open process");
            return;
        }

        let dll_path_cstr = CString::new(dll_path).unwrap();
        let dll_path_len = dll_path_cstr.to_bytes_with_nul().len();

        let alloc_address = VirtualAllocEx(
            process_handle,
            null_mut(),
            dll_path_len,
            MEM_COMMIT,
            PAGE_READWRITE,
        );

        if alloc_address.is_null() {
            println!("Failed to allocate memory in remote process");
            CloseHandle(process_handle);
            return;
        }

        let written = WriteProcessMemory(
            process_handle,
            alloc_address,
            dll_path_cstr.as_ptr() as *const _,
            dll_path_len,
            null_mut(),
        );

        if written == 0 {
            println!("Failed to write to process memory");
            CloseHandle(process_handle);
            return;
        }

        let kernel32 = GetModuleHandleA(CString::new("kernel32.dll").unwrap().as_ptr());
        let load_library_addr = GetProcAddress(kernel32, CString::new("LoadLibraryA").unwrap().as_ptr());

        let thread_handle = CreateRemoteThread(
            process_handle,
            null_mut(),
            0,
            Some(std::mem::transmute(load_library_addr)),
            alloc_address,
            0,
            null_mut(),
        );

        if thread_handle.is_null() {
            println!("Failed to create remote thread");
        } else {
            println!("DLL injected successfully");
            CloseHandle(thread_handle);
        }

        CloseHandle(process_handle);
    }
}