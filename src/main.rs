// SPDX-FileCopyrightText: 2026 Ame <ame@akeoot.org>
// SPDX-License-Identifier: GPL-3.0-or-later

use std::{error::Error, ffi::c_int};

slint::include_modules!();

unsafe extern "C" {
    // Example C signature: int add_test(int a, int b);
    fn add_test(a: c_int, b: c_int) -> c_int;
}

fn main() -> Result<(), Box<dyn Error>> {
    // Linking test
    let a = 2;
    let b = 3;

    let c_result: c_int = unsafe { add_test(a, b) };
    let result: i32 = c_result;

    println!("Result: {}", result);

    // DEMO!
    let ui = AppWindow::new()?;
    let ui_handle = ui.as_weak();

    ui.on_request_increase_value(move || {
        let ui = ui_handle.unwrap();
        ui.set_counter(ui.get_counter() + 1);
    });

    ui.run()?;

    Ok(())
}
