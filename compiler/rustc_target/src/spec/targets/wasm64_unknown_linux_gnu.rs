//! WebAssembly as one more machine of Linux, with glibc: for a Linux kernel that
//! is itself WebAssembly (<https://github.com/pithings/unkernel>), and whose
//! system calls, structures and threads are those of every other machine.
//!
//! So this is a Unix, unlike the other WebAssembly targets: programs and shared
//! libraries are position-independent and loaded by glibc's dynamic linker, the
//! C library and startup files come from the C compiler, which links, and a
//! panic unwinds, by WebAssembly's own exceptions.

use crate::spec::{
    Arch, BinaryFormat, Cc, Env, LinkerFlavor, Os, Target, TargetMetadata, TargetOptions,
    add_link_args, cvs,
};

pub(crate) fn target() -> Target {
    // As Linux's linkers do for Rust's other targets: a library that nothing is
    // used of isn't loaded.
    let mut pre_link_args =
        TargetOptions::link_args(LinkerFlavor::WasmLld(Cc::No), &["--as-needed"]);
    add_link_args(&mut pre_link_args, LinkerFlavor::WasmLld(Cc::Yes), &["-Wl,--as-needed"]);

    Target {
        llvm_target: "wasm64-unknown-linux-gnu".into(),
        metadata: TargetMetadata {
            description: Some("WebAssembly as a machine of Linux, with glibc".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(true),
        },
        pointer_width: 64,
        data_layout: "e-m:e-p:64:64-p10:8:8-p20:8:8-i64:64-i128:128-n32:64-S128-ni:1:10:20".into(),
        arch: Arch::Wasm64,
        options: TargetOptions {
            os: Os::Linux,
            env: Env::Gnu,
            families: cvs!["unix"],

            is_like_wasm: true,
            binary_format: BinaryFormat::Wasm,
            // What the machine's processors have: every object is made for all of it.
            features: "+atomics,+bulk-memory,-bulk-memory-opt,+exception-handling,\
                       +multivalue,+mutable-globals,+nontrapping-fptoint,+reference-types,\
                       +sign-ext,+simd128"
                .into(),
            max_atomic_width: Some(64),
            llvm_args: cvs!["-wasm-use-legacy-eh=false"],

            linker: Some("wasm64-unknown-linux-gnu-clang".into()),
            linker_flavor: LinkerFlavor::WasmLld(Cc::Yes),
            pre_link_args,

            // The linker keeps no section that it doesn't know, so what a Rust
            // `dylib` says of itself would be lost.
            dynamic_linking: true,
            only_cdylib: true,
            position_independent_executables: true,
            has_rpath: true,
            has_thread_local: true,

            // ELF's and gdb's: nothing here reads them.
            eh_frame_header: false,
            emit_debug_gdb_scripts: false,
            generate_arange_section: false,

            ..Default::default()
        },
    }
}
