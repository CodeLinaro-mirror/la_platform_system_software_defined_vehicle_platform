// Copyright 2024 Google LLC

use anyhow::bail;

/// This device test verifies that the vvmtruststore block device exists, thus, Cuttlefish
/// was called with the --vvmtruststore_path argument
#[test]
fn vvmtruststore_partition_block_device_exists() {
    assert!(std::path::Path::new("/dev/block/by-name/vvmtruststore").exists());
}

/// This device test verifies that the vvmtruststore image can be mounted, thus, Cuttlefish
/// was called with the --vvmtruststore_path argument, AND a valid image was passed in
// TODO: b/374973169 - once the vvmtruststore partition is supported on CI, make this a more simple
//       and useful test that verifies that SDV mounts the vvmtruststore partition.
#[test]
fn vvmtruststore_partition_can_be_mounted() -> anyhow::Result<()> {
    let source = c"/dev/block/by-name/vvmtruststore";
    let mountpoint = c"/vvmtruststore";
    let fstype = c"ext4";

    // SAFETY: The source, target and fstype are valid C strings. None of these pointers are
    // retained after mount returns.
    let ret = unsafe {
        libc::mount(
            source.as_ptr(),
            mountpoint.as_ptr(),
            fstype.as_ptr(),
            libc::MS_NOATIME | libc::MS_NOSUID | libc::MS_NODEV | libc::MS_NOEXEC,
            std::ptr::null(),
        )
    };
    if ret < 0 {
        bail!("mount failed: {}", std::io::Error::last_os_error());
    }

    // SAFETY: The target is a valid C string.
    let ret = unsafe { libc::umount(mountpoint.as_ptr()) };
    if ret < 0 {
        bail!("umount failed: {}", std::io::Error::last_os_error());
    }

    Ok(())
}
