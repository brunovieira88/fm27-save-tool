#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Region {
    pub start: u64,
    pub len: u64,
}

impl Region {
    pub fn contains(&self, address: u64, len: u64) -> bool {
        address >= self.start
            && address.checked_add(len).is_some_and(|end| end <= self.start + self.len)
    }
}

/// Memory the module may read and change, kept abstract so tests need no game.
pub trait Memory {
    /// Writable data regions only. Code is never listed.
    fn data_regions(&self) -> Vec<Region>;
    fn read(&self, address: u64, buffer: &mut [u8]) -> bool;
    fn write(&self, address: u64, bytes: &[u8]) -> bool;

    /// Stops the process until the returned value is dropped, so it never sees
    /// a change made of several writes half done. On macOS the caller runs in
    /// that process: a stopped thread may hold the allocator's lock, so nothing
    /// may allocate or free memory until the value is dropped.
    fn pause(&self) -> Option<Box<dyn std::any::Any>> {
        None
    }

    /// The process whose memory this is.
    fn pid(&self) -> u32 {
        std::process::id()
    }
}

#[cfg(target_os = "macos")]
pub use process::ProcessMemory;

#[cfg(windows)]
pub use windows_process::ProcessMemory;

/// The memory of another process on Windows, which the system lets a program
/// of the same user read and change from outside, so nothing is injected.
#[cfg(windows)]
mod windows_process {
    use super::{Memory, Region};
    use std::ffi::c_void;
    use std::mem::{size_of, MaybeUninit};

    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::Diagnostics::Debug::{ReadProcessMemory, WriteProcessMemory};
    use windows_sys::Win32::System::Memory::{
        VirtualQueryEx, MEMORY_BASIC_INFORMATION, MEM_COMMIT, PAGE_GUARD, PAGE_READWRITE,
        PAGE_WRITECOPY,
    };
    use windows_sys::Win32::System::Threading::{
        OpenProcess, PROCESS_QUERY_INFORMATION, PROCESS_VM_OPERATION, PROCESS_VM_READ,
        PROCESS_SUSPEND_RESUME, PROCESS_VM_WRITE,
    };

    #[link(name = "ntdll")]
    extern "system" {
        fn NtSuspendProcess(process: HANDLE) -> i32;
        fn NtResumeProcess(process: HANDLE) -> i32;
    }

    /// Resumes the process when dropped, also after an error or a panic.
    struct Paused(HANDLE);

    impl Paused {
        fn new(pid: u32) -> Option<Self> {
            let handle = unsafe { OpenProcess(PROCESS_SUSPEND_RESUME, 0, pid) };
            if handle.is_null() {
                return None;
            }
            if unsafe { NtSuspendProcess(handle) } < 0 {
                unsafe { CloseHandle(handle) };
                return None;
            }
            Some(Self(handle))
        }
    }

    impl Drop for Paused {
        fn drop(&mut self) {
            unsafe {
                NtResumeProcess(self.0);
                CloseHandle(self.0);
            }
        }
    }

    pub struct ProcessMemory {
        handle: HANDLE,
        pid: u32,
    }

    // The handle is only used through the system calls, which are thread safe.
    unsafe impl Send for ProcessMemory {}

    impl ProcessMemory {
        pub fn open(pid: u32) -> Option<Self> {
            let access =
                PROCESS_QUERY_INFORMATION | PROCESS_VM_READ | PROCESS_VM_WRITE | PROCESS_VM_OPERATION;
            let handle = unsafe { OpenProcess(access, 0, pid) };
            (!handle.is_null()).then_some(Self { handle, pid })
        }

        fn query(&self, address: u64) -> Option<MEMORY_BASIC_INFORMATION> {
            let mut info = MaybeUninit::<MEMORY_BASIC_INFORMATION>::zeroed();
            let written = unsafe {
                VirtualQueryEx(
                    self.handle,
                    address as *const c_void,
                    info.as_mut_ptr(),
                    size_of::<MEMORY_BASIC_INFORMATION>(),
                )
            };
            (written != 0).then(|| unsafe { info.assume_init() })
        }
    }

    impl Drop for ProcessMemory {
        fn drop(&mut self) {
            unsafe { CloseHandle(self.handle) };
        }
    }

    /// Committed, writable and not code, like the macOS rule.
    fn is_data(info: &MEMORY_BASIC_INFORMATION) -> bool {
        let writable = info.Protect & (PAGE_READWRITE | PAGE_WRITECOPY) != 0;
        info.State == MEM_COMMIT && writable && info.Protect & PAGE_GUARD == 0
    }

    impl Memory for ProcessMemory {
        fn data_regions(&self) -> Vec<Region> {
            let mut regions = Vec::new();
            let mut address = 0u64;
            while let Some(info) = self.query(address) {
                let start = info.BaseAddress as u64;
                let len = info.RegionSize as u64;
                if len == 0 {
                    break;
                }
                if is_data(&info) {
                    regions.push(Region { start, len });
                }
                address = start + len;
            }
            regions
        }

        fn read(&self, address: u64, buffer: &mut [u8]) -> bool {
            let mut copied = 0usize;
            let ok = unsafe {
                ReadProcessMemory(
                    self.handle,
                    address as *const c_void,
                    buffer.as_mut_ptr() as *mut c_void,
                    buffer.len(),
                    &mut copied,
                )
            };
            ok != 0 && copied == buffer.len()
        }

        fn write(&self, address: u64, bytes: &[u8]) -> bool {
            let mut copied = 0usize;
            let ok = unsafe {
                WriteProcessMemory(
                    self.handle,
                    address as *const c_void,
                    bytes.as_ptr() as *const c_void,
                    bytes.len(),
                    &mut copied,
                )
            };
            ok != 0 && copied == bytes.len()
        }

        fn pause(&self) -> Option<Box<dyn std::any::Any>> {
            Paused::new(self.pid).map(|paused| Box::new(paused) as Box<dyn std::any::Any>)
        }

        fn pid(&self) -> u32 {
            self.pid
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn reads_and_writes_its_own_memory() {
            let memory = ProcessMemory::open(std::process::id()).expect("open own process");
            let mut data = vec![7u8; 4096];
            let address = data.as_mut_ptr() as u64;
            let regions = memory.data_regions();
            assert!(regions.iter().any(|region| region.contains(address, data.len() as u64)));

            let mut read = [0u8; 4];
            assert!(memory.read(address, &mut read));
            assert_eq!(read, [7; 4]);

            assert!(memory.write(address, &[1, 2, 3, 4]));
            assert_eq!(std::hint::black_box(&data)[..4], [1, 2, 3, 4]);
            assert_eq!(memory.pid(), std::process::id());
        }
    }
}

#[cfg(target_os = "macos")]
mod process {
    use super::{Memory, Region};
    use std::mem::{size_of, MaybeUninit};

    use mach2::kern_return::KERN_SUCCESS;
    use mach2::mach_init::mach_thread_self;
    use mach2::mach_port::mach_port_deallocate;
    use mach2::mach_types::{thread_act_array_t, thread_act_t};
    use mach2::message::mach_msg_type_number_t;
    use mach2::port::mach_port_t;
    use mach2::task::task_threads;
    use mach2::thread_act::{thread_resume, thread_suspend};
    use mach2::traps::mach_task_self;
    use mach2::vm::{mach_vm_deallocate, mach_vm_read_overwrite, mach_vm_region, mach_vm_write};
    use mach2::vm_prot::{VM_PROT_EXECUTE, VM_PROT_READ, VM_PROT_WRITE};
    use mach2::vm_region::{
        vm_region_basic_info_64, vm_region_info_t, VM_REGION_BASIC_INFO_64,
    };
    use mach2::vm_types::{mach_vm_address_t, mach_vm_size_t};

    /// The other threads of this process, listed by the kernel in memory that
    /// does not come from the allocator. Resumes them when dropped.
    struct Paused {
        threads: thread_act_array_t,
        count: mach_msg_type_number_t,
        /// How many of the listed threads were gone through.
        reached: usize,
        own: thread_act_t,
    }

    impl Paused {
        fn list() -> Option<Self> {
            let mut threads: thread_act_array_t = std::ptr::null_mut();
            let mut count = 0;
            let result = unsafe { task_threads(mach_task_self(), &mut threads, &mut count) };
            (result == KERN_SUCCESS).then(|| Self {
                threads,
                count,
                reached: 0,
                own: unsafe { mach_thread_self() },
            })
        }

        fn thread(&self, index: usize) -> thread_act_t {
            unsafe { *self.threads.add(index) }
        }

        /// Leaves out this thread, and forgets those that ended meanwhile.
        fn suspend(&mut self) {
            while self.reached < self.count as usize {
                let thread = self.thread(self.reached);
                if thread != self.own && unsafe { thread_suspend(thread) } != KERN_SUCCESS {
                    unsafe {
                        mach_port_deallocate(mach_task_self(), thread);
                        *self.threads.add(self.reached) = self.own;
                    }
                }
                self.reached += 1;
            }
        }
    }

    impl Drop for Paused {
        fn drop(&mut self) {
            let task = unsafe { mach_task_self() };
            for index in 0..self.reached {
                let thread = self.thread(index);
                if thread != self.own {
                    unsafe {
                        thread_resume(thread);
                        mach_port_deallocate(task, thread);
                    }
                }
            }
            let len = self.count as usize * size_of::<thread_act_t>();
            unsafe {
                mach_vm_deallocate(task, self.threads as mach_vm_address_t, len as mach_vm_size_t);
                mach_port_deallocate(task, self.own);
            }
        }
    }

    /// The memory of the process this module runs in. The kernel performs each
    /// copy, so a region that disappears returns an error instead of crashing.
    pub struct ProcessMemory {
        task: mach_port_t,
    }

    impl ProcessMemory {
        pub fn current() -> Self {
            Self { task: unsafe { mach_task_self() } }
        }

        fn next_region(&self, from: u64) -> Option<(Region, i32)> {
            let mut address: mach_vm_address_t = from;
            let mut len: mach_vm_size_t = 0;
            let mut info = MaybeUninit::<vm_region_basic_info_64>::zeroed();
            let mut count = (size_of::<vm_region_basic_info_64>() / size_of::<i32>()) as mach_msg_type_number_t;
            let mut object: mach_port_t = 0;
            let result = unsafe {
                mach_vm_region(
                    self.task,
                    &mut address,
                    &mut len,
                    VM_REGION_BASIC_INFO_64,
                    info.as_mut_ptr() as vm_region_info_t,
                    &mut count,
                    &mut object,
                )
            };
            if result != KERN_SUCCESS {
                return None;
            }
            let protection = unsafe { info.assume_init() }.protection;
            Some((Region { start: address, len }, protection))
        }
    }

    impl Memory for ProcessMemory {
        fn data_regions(&self) -> Vec<Region> {
            let wanted = VM_PROT_READ | VM_PROT_WRITE;
            let mut regions = Vec::new();
            let mut address = 0;
            while let Some((region, protection)) = self.next_region(address) {
                if protection & wanted == wanted && protection & VM_PROT_EXECUTE == 0 {
                    regions.push(region);
                }
                address = region.start + region.len;
            }
            regions
        }

        fn read(&self, address: u64, buffer: &mut [u8]) -> bool {
            let mut copied: mach_vm_size_t = 0;
            let result = unsafe {
                mach_vm_read_overwrite(
                    self.task,
                    address,
                    buffer.len() as mach_vm_size_t,
                    buffer.as_mut_ptr() as mach_vm_address_t,
                    &mut copied,
                )
            };
            result == KERN_SUCCESS && copied == buffer.len() as mach_vm_size_t
        }

        fn write(&self, address: u64, bytes: &[u8]) -> bool {
            let result = unsafe {
                mach_vm_write(self.task, address, bytes.as_ptr() as usize, bytes.len() as u32)
            };
            result == KERN_SUCCESS
        }

        fn pause(&self) -> Option<Box<dyn std::any::Any>> {
            // The box is allocated before the first thread stops.
            let mut paused = Box::new(Paused::list()?);
            paused.suspend();
            Some(paused)
        }
    }
}
