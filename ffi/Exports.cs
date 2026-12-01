// SPDX-FileCopyrightText: 2026 Ame <ame@akeoot.org>
// SPDX-License-Identifier: GPL-3.0-or-later

using System.Runtime.InteropServices;

namespace ZenMonitor;

public static class Exports
{
    // Test export...
    [UnmanagedCallersOnly(EntryPoint = "add_test")]
    public static int Add(int a, int b)
    {
        return a + b;
    }
}
