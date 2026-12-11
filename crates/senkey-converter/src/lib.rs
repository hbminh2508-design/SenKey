// SenKey - Modern Vietnamese Input Method
// Derived in part from UVConverter 1.1.3b (Copyright (C) 1998-2002 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

#![forbid(unsafe_code)]

//! Safe Rust Vietnamese encoding converter supporting 19 Vietnamese character sets.

pub mod codecs;
pub mod tables;

use codecs::{std_remove_tone, std_to_lower, std_to_upper, Codec, Reader};
use tables::INVALID_STD_CHAR;
use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Charset {
    UnicodeUtf16Le,
    Utf8,
    NcrDec,
    NcrHex,
    UnicodeDecomposed,
    WinCp1258,
    UnicodeCString,
    Viqr,
    Utf8Viqr,
    Tcvn3,
    Vps,
    Viscii,
    BkHcm1,
    VietwareF,
    Isc,
    VniWin,
    BkHcm2,
    VietwareX,
    VniMac,
}

impl Charset {
    pub const ALL: [Charset; 19] = [
        Self::UnicodeUtf16Le,
        Self::Utf8,
        Self::NcrDec,
        Self::NcrHex,
        Self::UnicodeDecomposed,
        Self::WinCp1258,
        Self::UnicodeCString,
        Self::Viqr,
        Self::Utf8Viqr,
        Self::Tcvn3,
        Self::Vps,
        Self::Viscii,
        Self::BkHcm1,
        Self::VietwareF,
        Self::Isc,
        Self::VniWin,
        Self::BkHcm2,
        Self::VietwareX,
        Self::VniMac,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::UnicodeUtf16Le => "UNICODE",
            Self::Utf8 => "UTF-8",
            Self::NcrDec => "NCR-DEC",
            Self::NcrHex => "NCR-HEX",
            Self::UnicodeDecomposed => "UNI-COMP",
            Self::WinCp1258 => "WINCP-1258",
            Self::UnicodeCString => "UNI-CSTRING",
            Self::Viqr => "VIQR",
            Self::Utf8Viqr => "UVIQR",
            Self::Tcvn3 => "TCVN3",
            Self::Vps => "VPS",
            Self::Viscii => "VISCII",
            Self::BkHcm1 => "BKHCM1",
            Self::VietwareF => "VIETWARE-F",
            Self::Isc => "ISC",
            Self::VniWin => "VNI-WIN",
            Self::BkHcm2 => "BKHCM2",
            Self::VietwareX => "VIETWARE-X",
            Self::VniMac => "VNI-MAC",
        }
    }

    pub fn from_name(name: &str) -> Option<Self> {
        match name.trim().to_ascii_uppercase().as_str() {
            "UNICODE" | "UTF-16LE" | "UTF16" => Some(Self::UnicodeUtf16Le),
            "UTF-8" | "UTF8" => Some(Self::Utf8),
            "NCR-DEC" | "NCR_DEC" => Some(Self::NcrDec),
            "NCR-HEX" | "NCR_HEX" => Some(Self::NcrHex),
            "UNI-COMP" | "UNI_COMP" | "NFD" => Some(Self::UnicodeDecomposed),
            "WINCP-1258" | "CP1258" | "WINDOWS-1258" => Some(Self::WinCp1258),
            "UNI-CSTRING" | "CSTRING" => Some(Self::UnicodeCString),
            "VIQR" => Some(Self::Viqr),
            "UVIQR" | "UTF8VIQR" => Some(Self::Utf8Viqr),
            "TCVN3" | "ABC" => Some(Self::Tcvn3),
            "VPS" => Some(Self::Vps),
            "VISCII" => Some(Self::Viscii),
            "BKHCM1" => Some(Self::BkHcm1),
            "VIETWARE-F" | "VIETWAREF" => Some(Self::VietwareF),
            "ISC" => Some(Self::Isc),
            "VNI-WIN" | "VNI" | "VNIWIN" => Some(Self::VniWin),
            "BKHCM2" => Some(Self::BkHcm2),
            "VIETWARE-X" | "VIETWAREX" => Some(Self::VietwareX),
            "VNI-MAC" | "VNIMAC" => Some(Self::VniMac),
            _ => None,
        }
    }

    pub const fn to_uvconv_id(self) -> i32 {
        match self {
            Self::UnicodeUtf16Le => 0,
            Self::Utf8 => 1,
            Self::NcrDec => 2,
            Self::NcrHex => 3,
            Self::UnicodeDecomposed => 4,
            Self::WinCp1258 => 5,
            Self::UnicodeCString => 6,
            Self::Viqr => 10,
            Self::Utf8Viqr => 11,
            Self::Tcvn3 => 20,
            Self::Vps => 21,
            Self::Viscii => 22,
            Self::BkHcm1 => 23,
            Self::VietwareF => 24,
            Self::Isc => 25,
            Self::VniWin => 40,
            Self::BkHcm2 => 41,
            Self::VietwareX => 42,
            Self::VniMac => 43,
        }
    }

    /// True if all 186 Vietnamese alphabetic letters (both upper and lower case)
    /// have distinct code points enabling lossless UTF-8 -> X -> UTF-8 round-trip.
    pub const fn is_lossless_roundtrip(self) -> bool {
        matches!(
            self,
            Self::UnicodeUtf16Le
                | Self::Utf8
                | Self::NcrDec
                | Self::NcrHex
                | Self::UnicodeDecomposed
                | Self::WinCp1258
                | Self::UnicodeCString
                | Self::Viqr
                | Self::Utf8Viqr
                | Self::Isc
                | Self::VniWin
                | Self::BkHcm2
                | Self::VietwareX
                | Self::VniMac
        )
    }

    /// True if lowercase Vietnamese letters round-trip losslessly (TCVN3, Vietware-F,
    /// BKHCM1, etc. collapse certain uppercase accented vowels onto lowercase or overlapping codes).
    pub const fn is_lowercase_lossless_roundtrip(self) -> bool {
        !matches!(self, Self::Vps | Self::Viscii | Self::BkHcm1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConvertOptions {
    pub viqr_mixed: bool,
    pub viqr_escape: bool,
    pub to_upper: bool,
    pub to_lower: bool,
    pub remove_tone: bool,
}

impl Default for ConvertOptions {
    fn default() -> Self {
        Self {
            viqr_mixed: false,
            viqr_escape: true,
            to_upper: false,
            to_lower: false,
            remove_tone: false,
        }
    }
}

#[derive(Debug, Error)]
pub enum ConvertError {
    #[error("converted output is not valid UTF-8: {0}")]
    InvalidUtf8(#[from] std::string::FromUtf8Error),
}

/// Converts raw bytes from `from` charset to `to` charset.
pub fn convert_bytes(from: Charset, to: Charset, input: &[u8], opts: &ConvertOptions) -> Vec<u8> {
    let mut in_codec = Codec::for_charset(from);
    let mut out_codec = Codec::for_charset(to);
    let mut reader = Reader::new(input);
    let mut out = Vec::with_capacity(input.len() * 2);

    while !reader.eos() {
        let Some(mut std_char) = in_codec.next_input(&mut reader, opts) else {
            break;
        };
        if std_char != INVALID_STD_CHAR {
            if opts.to_lower {
                std_char = std_to_lower(std_char);
            } else if opts.to_upper {
                std_char = std_to_upper(std_char);
            }
            if opts.remove_tone {
                std_char = std_remove_tone(std_char);
            }
            out_codec.put_char(&mut out, std_char, opts);
        }
    }
    out
}

/// Converts a UTF-8 string into target charset bytes.
pub fn utf8_to_charset(to: Charset, input: &str, opts: &ConvertOptions) -> Vec<u8> {
    convert_bytes(Charset::Utf8, to, input.as_bytes(), opts)
}

/// Converts bytes in `from` charset to a UTF-8 `String`.
pub fn charset_to_utf8(
    from: Charset,
    input: &[u8],
    opts: &ConvertOptions,
) -> Result<String, ConvertError> {
    let bytes = convert_bytes(from, Charset::Utf8, input, opts);
    Ok(String::from_utf8(bytes)?)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;

    #[test]
    fn lossless_charsets_roundtrip_all_186_vietnamese_letters() {
        let sample = "AaÁáÀàẢảÃãẠạÂâẤấẦầẨẩẪẫẬậĂăẮắẰằẲẳẴẵẶặĐđ\
                      EeÉéÈèẺẻẼẽẸẹÊêẾếỀềỂểỄễỆệIiÍíÌìỈỉĨĩỊị\
                      OoÓóÒòỎỏÕõỌọÔôỐốỒồỔổỖỗỘộƠơỚớỜờỞởỠỡỢợ\
                      UuÚúÙùỦủŨũỤụƯưỨứỪừỬửỮữỰựYyÝýỲỳỶỷỸỹỴỵ";
        let viqr_word_sample = "A a Á á À à Ả ả Ã ã Ạ ạ Â â Ấ ấ Ầ ầ Ẩ ẩ Ẫ ẫ Ậ ậ Ă ă Ắ ắ Ằ ằ Ẳ ẳ Ẵ ẵ Ặ ặ Đ đ \
                                E e É é È è Ẻ ẻ Ẽ ẽ Ẹ ẹ Ê ê Ế ế Ề ề Ể ể Ễ ễ Ệ ệ I i Í í Ì ì Ỉ ỉ Ĩ ĩ Ị ị \
                                O o Ó ó Ò ò Ỏ ỏ Õ õ Ọ ọ Ô ô Ố ố Ồ ồ Ổ ổ Ỗ ỗ Ộ ộ Ơ ơ Ớ ớ Ờ ờ Ở ở Ỡ ỡ Ợ ợ \
                                U u Ú ú Ù ù Ủ ủ Ũ ũ Ụ ụ Ư ư Ứ ứ Ừ ừ Ử ử Ữ ữ Ự ự Y y Ý ý Ỳ ỳ Ỷ ỷ Ỹ ỹ Ỵ ỵ";
        let opts = ConvertOptions::default();
        for charset in Charset::ALL {
            if !charset.is_lossless_roundtrip() {
                continue;
            }
            let input = if matches!(charset, Charset::Viqr | Charset::Utf8Viqr) {
                viqr_word_sample
            } else {
                sample
            };
            let encoded = utf8_to_charset(charset, input, &opts);
            let decoded = charset_to_utf8(charset, &encoded, &opts).unwrap();
            assert_eq!(
                decoded, input,
                "Round-trip mismatch for lossless charset {:?}",
                charset
            );
        }
    }

    #[test]
    fn tcvn3_lowercase_roundtrips_and_uppercase_documents_collapse() {
        let lower = "tiếng việt chuẩn quốc ngữ ă â đ ê ô ơ ư";
        let opts = ConvertOptions::default();
        let enc = utf8_to_charset(Charset::Tcvn3, lower, &opts);
        let dec = charset_to_utf8(Charset::Tcvn3, &enc, &opts).unwrap();
        assert_eq!(dec, lower);

        // Uppercase accented vowels in TCVN3 collapse to lowercase codepoints
        let upper = "TIẾNG VIỆT";
        let enc_u = utf8_to_charset(Charset::Tcvn3, upper, &opts);
        let dec_u = charset_to_utf8(Charset::Tcvn3, &enc_u, &opts).unwrap();
        assert_eq!(dec_u, "TIếNG VIệT");
    }

    #[test]
    fn options_to_upper_lower_remove_tone() {
        let mut opts = ConvertOptions {
            remove_tone: true,
            ..Default::default()
        };
        let stripped = charset_to_utf8(
            Charset::Utf8,
            &utf8_to_charset(Charset::Utf8, "Tiếng Việt Nam", &opts),
            &ConvertOptions::default(),
        )
        .unwrap();
        assert_eq!(stripped, "Tieng Viet Nam");

        opts.remove_tone = false;
        opts.to_upper = true;
        let up = charset_to_utf8(
            Charset::Utf8,
            &utf8_to_charset(Charset::Utf8, "tiếng việt", &opts),
            &ConvertOptions::default(),
        )
        .unwrap();
        assert_eq!(up, "TIẾNG VIỆT");
    }
}
