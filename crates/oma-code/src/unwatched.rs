//! The compiler of TypeScript can watch folders. Nobody here asks for that, but every start would load the two frameworks
//! of macOS that it needs for it, and that takes nearly as long as the rest of the start. The linker leaves them out when
//! it finds their functions here.

macro_rules! nobody_calls {
    ($($name:ident)*) => {$(
        #[unsafe(no_mangle)]
        extern "C" fn $name() {
            std::process::abort();
        }
    )*};
}

nobody_calls! {
    CFArrayCreate CFArrayGetValueAtIndex CFRelease CFStringCreateMutableCopy CFStringCreateWithCString CFStringFold
    CFStringGetCString CFStringGetLength CFStringGetMaximumSizeForEncoding CFStringNormalize
    FSEventStreamCreate FSEventStreamFlushSync FSEventStreamInvalidate FSEventStreamRelease
    FSEventStreamSetDispatchQueue FSEventStreamStart FSEventStreamStop FSEventsGetCurrentEventId
}
