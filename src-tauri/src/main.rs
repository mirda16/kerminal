// Copyright (C) 2026 Bùi Thanh Xuân (klpod221)
// SPDX-License-Identifier: GPL-3.0-or-later

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // Disable the DMABUF renderer by default (avoids graphical artifacts on some
    // drivers), but let the user override it, e.g. WEBKIT_DISABLE_DMABUF_RENDERER=0
    // restores GPU buffer sharing, which is much faster on HiDPI screens.
    #[cfg(target_os = "linux")]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1");
    }

    kerminal::main();
}
