// SenKey - Modern Vietnamese Input Method
// Copyright (C) 2026 SenKey Contributors
// SPDX-License-Identifier: GPL-3.0-or-later

//! Stable COM CLSID and TSF Language Profile GUID definitions for SenKey.

/// Primary COM CLSID for SenKey's TSF Text Input Processor:
/// `{A7C49B12-4F8E-4D1B-9A36-5E71F082D419}`
pub const CLSID_SENKEY_TIP_BYTES: u128 = 0xa7c4_9b12_4f8e_4d1b_9a36_5e71_f082_d419;
pub const CLSID_SENKEY_TIP_STR: &str = "{A7C49B12-4F8E-4D1B-9A36-5E71F082D419}";

/// TSF Input Processor Profile GUID for Vietnamese (SenKey):
/// `{B8D5A203-71C4-49E2-8F4A-2C61B903E528}`
pub const GUID_SENKEY_PROFILE_BYTES: u128 = 0xb8d5_a203_71c4_49e2_8f4a_2c61_b903_e528;
pub const GUID_SENKEY_PROFILE_STR: &str = "{B8D5A203-71C4-49E2-8F4A-2C61B903E528}";

/// TSF Language Bar button GUID for VIE/ENG indicator:
/// `{C9E6B314-82D5-4AF3-B05B-3D72CA14F637}`
pub const GUID_SENKEY_LANGBAR_ITEM_BYTES: u128 = 0xc9e6_b314_82d5_4af3_b05b_3d72_ca14_f637;
pub const GUID_SENKEY_LANGBAR_ITEM_STR: &str = "{C9E6B314-82D5-4AF3-B05B-3D72CA14F637}";

/// Vietnamese (Vietnam) `LANGID` (`vi-VN`, 0x042A).
pub const LANGID_VIETNAMESE: u16 = 0x042A;

/// Display name registered in Windows Settings -> Time & language -> Typing.
pub const SENKEY_PROFILE_DESCRIPTION: &str = "SenKey Vietnamese";

#[cfg(windows)]
pub const CLSID_SENKEY_TIP: windows_core::GUID =
    windows_core::GUID::from_u128(CLSID_SENKEY_TIP_BYTES);

#[cfg(windows)]
pub const GUID_SENKEY_PROFILE: windows_core::GUID =
    windows_core::GUID::from_u128(GUID_SENKEY_PROFILE_BYTES);

#[cfg(windows)]
pub const GUID_SENKEY_LANGBAR_ITEM: windows_core::GUID =
    windows_core::GUID::from_u128(GUID_SENKEY_LANGBAR_ITEM_BYTES);
