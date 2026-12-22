//! Who signed a running program, as macOS vouches for it.

use std::ffi::{c_int, c_void};
use std::ptr::null;

use mach2::kern_return::KERN_SUCCESS;
use mach2::port::mach_port_t;
use mach2::task::task_info;
use mach2::task_info::TASK_AUDIT_TOKEN;

type CFTypeRef = *const c_void;

const UTF8: u32 = 0x0800_0100;

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    static kCFTypeDictionaryKeyCallBacks: c_void;
    static kCFTypeDictionaryValueCallBacks: c_void;
    fn CFDataCreate(allocator: CFTypeRef, bytes: *const u8, length: isize) -> CFTypeRef;
    fn CFStringCreateWithBytes(
        allocator: CFTypeRef,
        bytes: *const u8,
        length: isize,
        encoding: u32,
        external: u8,
    ) -> CFTypeRef;
    fn CFDictionaryCreate(
        allocator: CFTypeRef,
        keys: *const CFTypeRef,
        values: *const CFTypeRef,
        count: isize,
        key_callbacks: *const c_void,
        value_callbacks: *const c_void,
    ) -> CFTypeRef;
    fn CFRelease(value: CFTypeRef);
}

#[link(name = "Security", kind = "framework")]
unsafe extern "C" {
    static kSecGuestAttributeAudit: CFTypeRef;
    fn SecCodeCopyGuestWithAttributes(
        host: CFTypeRef,
        attributes: CFTypeRef,
        flags: u32,
        guest: *mut CFTypeRef,
    ) -> c_int;
    fn SecRequirementCreateWithString(text: CFTypeRef, flags: u32, requirement: *mut CFTypeRef) -> c_int;
    fn SecCodeCheckValidity(code: CFTypeRef, flags: u32, requirement: CFTypeRef) -> c_int;
}

/// A Core Foundation object this holds a reference to.
struct Owned(CFTypeRef);

impl Owned {
    fn new(value: CFTypeRef) -> Option<Self> {
        (!value.is_null()).then_some(Self(value))
    }
}

impl Drop for Owned {
    fn drop(&mut self) {
        unsafe { CFRelease(self.0) };
    }
}

/// Whether the program behind `task` is signed by the developer `team`, with a certificate from Apple, and still
/// is what was signed. The task names the program, not its pid, which another program can take over.
pub(super) fn is_signed_by(task: mach_port_t, team: &str) -> bool {
    audit_token(task).is_some_and(|token| check(&token, team).is_some())
}

/// What the kernel calls the process behind `task`: its pid and which use of that pid, among others.
fn audit_token(task: mach_port_t) -> Option<[u32; 8]> {
    let mut token = [0u32; 8];
    let mut count = token.len() as u32;
    let code = unsafe { task_info(task, TASK_AUDIT_TOKEN, token.as_mut_ptr().cast(), &mut count) };
    (code == KERN_SUCCESS && count as usize == token.len()).then_some(token)
}

fn check(token: &[u32; 8], team: &str) -> Option<()> {
    let rule = format!("anchor apple generic and certificate leaf[subject.OU] = \"{team}\"");
    unsafe {
        let token = Owned::new(CFDataCreate(null(), token.as_ptr().cast(), size_of_val(token) as isize))?;
        let attributes = Owned::new(CFDictionaryCreate(
            null(),
            &kSecGuestAttributeAudit,
            &token.0,
            1,
            &raw const kCFTypeDictionaryKeyCallBacks,
            &raw const kCFTypeDictionaryValueCallBacks,
        ))?;
        let mut code = null();
        if SecCodeCopyGuestWithAttributes(null(), attributes.0, 0, &mut code) != 0 {
            return None;
        }
        let code = Owned::new(code)?;
        let text = Owned::new(CFStringCreateWithBytes(null(), rule.as_ptr(), rule.len() as isize, UTF8, 0))?;
        let mut requirement = null();
        if SecRequirementCreateWithString(text.0, 0, &mut requirement) != 0 {
            return None;
        }
        let requirement = Owned::new(requirement)?;
        (SecCodeCheckValidity(code.0, 0, requirement.0) == 0).then_some(())
    }
}

#[cfg(test)]
mod tests {
    use mach2::kern_return::kern_return_t;
    use mach2::traps::mach_task_self;

    use super::*;

    unsafe extern "C" {
        fn task_name_for_pid(target: mach_port_t, pid: c_int, name: *mut mach_port_t) -> kern_return_t;
    }

    #[test]
    fn a_program_without_a_developers_signature_is_not_anyones() {
        // A test binary is signed ad hoc at most.
        let own = unsafe { mach_task_self() };
        let token = audit_token(own).expect("this process's token");
        assert_eq!(token[5], std::process::id());
        assert!(!is_signed_by(own, "3JJX9QL35J"));
        assert!(!is_signed_by(own, ""));
    }

    #[test]
    #[ignore = "needs FMLENS_SIGNED_PID and FMLENS_SIGNED_TEAM: a running program and the developer team that signed it"]
    fn a_program_is_its_own_developers_and_no_one_elses() {
        let pid = std::env::var("FMLENS_SIGNED_PID").unwrap().parse().unwrap();
        let team = std::env::var("FMLENS_SIGNED_TEAM").unwrap();
        let mut task = 0;
        assert_eq!(unsafe { task_name_for_pid(mach_task_self(), pid, &mut task) }, KERN_SUCCESS);
        let started = std::time::Instant::now();
        assert!(is_signed_by(task, &team));
        println!("checked in {:?}", started.elapsed());
        assert!(!is_signed_by(task, "0000000000"));
    }
}
