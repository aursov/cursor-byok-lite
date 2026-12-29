mod desktop;
#[cfg(not(dev))]
mod frontend;
mod resource_limits;
mod startup;
mod tray;

// mimalloc returns memory to the OS on free so glibc does not keep pages
// and RSS can drop back to the silent-start baseline after the window closes.
#[global_allocator]
static GLOBAL_ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

pub fn run() -> std::process::ExitCode {
    desktop::run()
}
