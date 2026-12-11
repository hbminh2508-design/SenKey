// SenKey - Modern Vietnamese Input Method
// Derived in part from X-UniKey 1.0.4 (Copyright (C) 2000-2005 Pham Kim Long).
// SPDX-License-Identifier: GPL-3.0-or-later

//! Vietnamese syllable phonology tables: Vowel sequences, Consonant sequences,
//! and valid CV/VC/CVC combinations from `ukengine.cpp`.

use crate::lexi::VnLexiName;

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[allow(non_camel_case_types)]
pub enum VowelSeq {
    VsA = 0,
    VsAr,
    VsAb,
    VsE,
    VsEr,
    VsI,
    VsO,
    VsOr,
    VsOh,
    VsU,
    VsUh,
    VsY,
    VsAi,
    VsAo,
    VsAu,
    VsAy,
    VsAru,
    VsAry,
    VsEo,
    VsEu,
    VsEru,
    VsIa,
    VsIe,
    VsIer,
    VsIu,
    VsOa,
    VsOab,
    VsOe,
    VsOi,
    VsOri,
    VsOhi,
    VsUa,
    VsUar,
    VsUe,
    VsUer,
    VsUi,
    VsUo,
    VsUor,
    VsUoh,
    VsUu,
    VsUy,
    VsUha,
    VsUhi,
    VsUho,
    VsUhoh,
    VsUhu,
    VsYe,
    VsYer,
    VsIeu,
    VsIeru,
    VsOai,
    VsOay,
    VsOeo,
    VsUay,
    VsUary,
    VsUoi,
    VsUou,
    VsUori,
    VsUohi,
    VsUohu,
    VsUya,
    VsUye,
    VsUyer,
    VsUyu,
    VsUhoi,
    VsUhou,
    VsUhohi,
    VsUhohu,
    VsYeu,
    VsYeru,
}

#[repr(u8)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConSeq {
    CsB = 0,
    CsC,
    CsCh,
    CsD,
    CsDd,
    CsDz,
    CsG,
    CsGh,
    CsGi,
    CsGin,
    CsK,
    CsKh,
    CsL,
    CsM,
    CsN,
    CsNg,
    CsNgh,
    CsNh,
    CsP,
    CsPh,
    CsQ,
    CsQu,
    CsR,
    CsS,
    CsT,
    CsTh,
    CsTr,
    CsV,
    CsX,
}

#[derive(Debug, Clone, Copy)]
pub struct VowelSeqInfo {
    pub len: usize,
    pub complete: bool,
    pub con_suffix: bool,
    pub v: [Option<VnLexiName>; 3],
    pub sub: [Option<VowelSeq>; 3],
    pub roof_pos: Option<usize>,
    pub with_roof: Option<VowelSeq>,
    pub hook_pos: Option<usize>,
    pub with_hook: Option<VowelSeq>,
}

#[derive(Debug, Clone, Copy)]
pub struct ConSeqInfo {
    pub len: usize,
    pub c: [Option<VnLexiName>; 3],
    pub suffix: bool,
}

mod data {
    use super::*;
    use ConSeq::*;
    use VnLexiName::*;
    use VowelSeq::*;

    pub const VSEQ_LIST: [VowelSeqInfo; 70] = [
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(a), None, None],
            sub: [Some(VsA), None, None],
            roof_pos: None,
            with_roof: Some(VsAr),
            hook_pos: None,
            with_hook: Some(VsAb),
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(ar), None, None],
            sub: [Some(VsAr), None, None],
            roof_pos: Some(0),
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsAb),
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(ab), None, None],
            sub: [Some(VsAb), None, None],
            roof_pos: None,
            with_roof: Some(VsAr),
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(e), None, None],
            sub: [Some(VsE), None, None],
            roof_pos: None,
            with_roof: Some(VsEr),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(er), None, None],
            sub: [Some(VsEr), None, None],
            roof_pos: Some(0),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(i), None, None],
            sub: [Some(VsI), None, None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(o), None, None],
            sub: [Some(VsO), None, None],
            roof_pos: None,
            with_roof: Some(VsOr),
            hook_pos: None,
            with_hook: Some(VsOh),
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(or), None, None],
            sub: [Some(VsOr), None, None],
            roof_pos: Some(0),
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsOh),
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(oh), None, None],
            sub: [Some(VsOh), None, None],
            roof_pos: None,
            with_roof: Some(VsOr),
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(u), None, None],
            sub: [Some(VsU), None, None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsUh),
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(uh), None, None],
            sub: [Some(VsUh), None, None],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 1,
            complete: true,
            con_suffix: true,
            v: [Some(y), None, None],
            sub: [Some(VsY), None, None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(a), Some(i), None],
            sub: [Some(VsA), Some(VsAi), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(a), Some(o), None],
            sub: [Some(VsA), Some(VsAo), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(a), Some(u), None],
            sub: [Some(VsA), Some(VsAu), None],
            roof_pos: None,
            with_roof: Some(VsAru),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(a), Some(y), None],
            sub: [Some(VsA), Some(VsAy), None],
            roof_pos: None,
            with_roof: Some(VsAry),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(ar), Some(u), None],
            sub: [Some(VsAr), Some(VsAru), None],
            roof_pos: Some(0),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(ar), Some(y), None],
            sub: [Some(VsAr), Some(VsAry), None],
            roof_pos: Some(0),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(e), Some(o), None],
            sub: [Some(VsE), Some(VsEo), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: false,
            con_suffix: false,
            v: [Some(e), Some(u), None],
            sub: [Some(VsE), Some(VsEu), None],
            roof_pos: None,
            with_roof: Some(VsEru),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(er), Some(u), None],
            sub: [Some(VsEr), Some(VsEru), None],
            roof_pos: Some(0),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(i), Some(a), None],
            sub: [Some(VsI), Some(VsIa), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: false,
            con_suffix: true,
            v: [Some(i), Some(e), None],
            sub: [Some(VsI), Some(VsIe), None],
            roof_pos: None,
            with_roof: Some(VsIer),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(i), Some(er), None],
            sub: [Some(VsI), Some(VsIer), None],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(i), Some(u), None],
            sub: [Some(VsI), Some(VsIu), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(o), Some(a), None],
            sub: [Some(VsO), Some(VsOa), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsOab),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(o), Some(ab), None],
            sub: [Some(VsO), Some(VsOab), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(1),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(o), Some(e), None],
            sub: [Some(VsO), Some(VsOe), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(o), Some(i), None],
            sub: [Some(VsO), Some(VsOi), None],
            roof_pos: None,
            with_roof: Some(VsOri),
            hook_pos: None,
            with_hook: Some(VsOhi),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(or), Some(i), None],
            sub: [Some(VsOr), Some(VsOri), None],
            roof_pos: Some(0),
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsOhi),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(oh), Some(i), None],
            sub: [Some(VsOh), Some(VsOhi), None],
            roof_pos: None,
            with_roof: Some(VsOri),
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(u), Some(a), None],
            sub: [Some(VsU), Some(VsUa), None],
            roof_pos: None,
            with_roof: Some(VsUar),
            hook_pos: None,
            with_hook: Some(VsUha),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(u), Some(ar), None],
            sub: [Some(VsU), Some(VsUar), None],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: false,
            con_suffix: true,
            v: [Some(u), Some(e), None],
            sub: [Some(VsU), Some(VsUe), None],
            roof_pos: None,
            with_roof: Some(VsUer),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(u), Some(er), None],
            sub: [Some(VsU), Some(VsUer), None],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(u), Some(i), None],
            sub: [Some(VsU), Some(VsUi), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsUhi),
        },
        VowelSeqInfo {
            len: 2,
            complete: false,
            con_suffix: true,
            v: [Some(u), Some(o), None],
            sub: [Some(VsU), Some(VsUo), None],
            roof_pos: None,
            with_roof: Some(VsUor),
            hook_pos: None,
            with_hook: Some(VsUho),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(u), Some(or), None],
            sub: [Some(VsU), Some(VsUor), None],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsUoh),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(u), Some(oh), None],
            sub: [Some(VsU), Some(VsUoh), None],
            roof_pos: None,
            with_roof: Some(VsUor),
            hook_pos: Some(1),
            with_hook: Some(VsUhoh),
        },
        VowelSeqInfo {
            len: 2,
            complete: false,
            con_suffix: false,
            v: [Some(u), Some(u), None],
            sub: [Some(VsU), Some(VsUu), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsUhu),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(u), Some(y), None],
            sub: [Some(VsU), Some(VsUy), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(uh), Some(a), None],
            sub: [Some(VsUh), Some(VsUha), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(uh), Some(i), None],
            sub: [Some(VsUh), Some(VsUhi), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: false,
            con_suffix: true,
            v: [Some(uh), Some(o), None],
            sub: [Some(VsUh), Some(VsUho), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: Some(VsUhoh),
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(uh), Some(oh), None],
            sub: [Some(VsUh), Some(VsUhoh), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: false,
            v: [Some(uh), Some(u), None],
            sub: [Some(VsUh), Some(VsUhu), None],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: false,
            con_suffix: true,
            v: [Some(y), Some(e), None],
            sub: [Some(VsY), Some(VsYe), None],
            roof_pos: None,
            with_roof: Some(VsYer),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 2,
            complete: true,
            con_suffix: true,
            v: [Some(y), Some(er), None],
            sub: [Some(VsY), Some(VsYer), None],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(i), Some(e), Some(u)],
            sub: [Some(VsI), Some(VsIe), Some(VsIeu)],
            roof_pos: None,
            with_roof: Some(VsIeru),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(i), Some(er), Some(u)],
            sub: [Some(VsI), Some(VsIer), Some(VsIeru)],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(o), Some(a), Some(i)],
            sub: [Some(VsO), Some(VsOa), Some(VsOai)],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(o), Some(a), Some(y)],
            sub: [Some(VsO), Some(VsOa), Some(VsOay)],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(o), Some(e), Some(o)],
            sub: [Some(VsO), Some(VsOe), Some(VsOeo)],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(u), Some(a), Some(y)],
            sub: [Some(VsU), Some(VsUa), Some(VsUay)],
            roof_pos: None,
            with_roof: Some(VsUary),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(u), Some(ar), Some(y)],
            sub: [Some(VsU), Some(VsUar), Some(VsUary)],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(u), Some(o), Some(i)],
            sub: [Some(VsU), Some(VsUo), Some(VsUoi)],
            roof_pos: None,
            with_roof: Some(VsUori),
            hook_pos: None,
            with_hook: Some(VsUhoi),
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(u), Some(o), Some(u)],
            sub: [Some(VsU), Some(VsUo), Some(VsUou)],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsUhou),
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(u), Some(or), Some(i)],
            sub: [Some(VsU), Some(VsUor), Some(VsUori)],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: Some(VsUohi),
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(u), Some(oh), Some(i)],
            sub: [Some(VsU), Some(VsUoh), Some(VsUohi)],
            roof_pos: None,
            with_roof: Some(VsUori),
            hook_pos: Some(1),
            with_hook: Some(VsUhohi),
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(u), Some(oh), Some(u)],
            sub: [Some(VsU), Some(VsUoh), Some(VsUohu)],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(1),
            with_hook: Some(VsUhohu),
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(u), Some(y), Some(a)],
            sub: [Some(VsU), Some(VsUy), Some(VsUya)],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: true,
            v: [Some(u), Some(y), Some(e)],
            sub: [Some(VsU), Some(VsUy), Some(VsUye)],
            roof_pos: None,
            with_roof: Some(VsUyer),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: true,
            v: [Some(u), Some(y), Some(er)],
            sub: [Some(VsU), Some(VsUy), Some(VsUyer)],
            roof_pos: Some(2),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(u), Some(y), Some(u)],
            sub: [Some(VsU), Some(VsUy), Some(VsUyu)],
            roof_pos: None,
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(uh), Some(o), Some(i)],
            sub: [Some(VsUh), Some(VsUho), Some(VsUhoi)],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: Some(VsUhohi),
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(uh), Some(o), Some(u)],
            sub: [Some(VsUh), Some(VsUho), Some(VsUhou)],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: Some(VsUhohu),
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(uh), Some(oh), Some(i)],
            sub: [Some(VsUh), Some(VsUhoh), Some(VsUhohi)],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(uh), Some(oh), Some(u)],
            sub: [Some(VsUh), Some(VsUhoh), Some(VsUhohu)],
            roof_pos: None,
            with_roof: None,
            hook_pos: Some(0),
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: false,
            con_suffix: false,
            v: [Some(y), Some(e), Some(u)],
            sub: [Some(VsY), Some(VsYe), Some(VsYeu)],
            roof_pos: None,
            with_roof: Some(VsYeru),
            hook_pos: None,
            with_hook: None,
        },
        VowelSeqInfo {
            len: 3,
            complete: true,
            con_suffix: false,
            v: [Some(y), Some(er), Some(u)],
            sub: [Some(VsY), Some(VsYer), Some(VsYeru)],
            roof_pos: Some(1),
            with_roof: None,
            hook_pos: None,
            with_hook: None,
        },
    ];

    pub const CSEQ_LIST: [ConSeqInfo; 29] = [
        ConSeqInfo {
            len: 1,
            c: [Some(b), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(c), None, None],
            suffix: true,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(c), Some(h), None],
            suffix: true,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(d), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(dd), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(d), Some(z), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(g), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(g), Some(h), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(g), Some(i), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 3,
            c: [Some(g), Some(i), Some(n)],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(k), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(k), Some(h), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(l), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(m), None, None],
            suffix: true,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(n), None, None],
            suffix: true,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(n), Some(g), None],
            suffix: true,
        },
        ConSeqInfo {
            len: 3,
            c: [Some(n), Some(g), Some(h)],
            suffix: false,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(n), Some(h), None],
            suffix: true,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(p), None, None],
            suffix: true,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(p), Some(h), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(q), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(q), Some(u), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(r), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(s), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(t), None, None],
            suffix: true,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(t), Some(h), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 2,
            c: [Some(t), Some(r), None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(v), None, None],
            suffix: false,
        },
        ConSeqInfo {
            len: 1,
            c: [Some(x), None, None],
            suffix: false,
        },
    ];

    pub const ALL_VOWEL_SEQS: [VowelSeq; 70] = [
        VsA, VsAr, VsAb, VsE, VsEr, VsI, VsO, VsOr, VsOh, VsU, VsUh, VsY, VsAi, VsAo, VsAu, VsAy,
        VsAru, VsAry, VsEo, VsEu, VsEru, VsIa, VsIe, VsIer, VsIu, VsOa, VsOab, VsOe, VsOi, VsOri,
        VsOhi, VsUa, VsUar, VsUe, VsUer, VsUi, VsUo, VsUor, VsUoh, VsUu, VsUy, VsUha, VsUhi, VsUho,
        VsUhoh, VsUhu, VsYe, VsYer, VsIeu, VsIeru, VsOai, VsOay, VsOeo, VsUay, VsUary, VsUoi,
        VsUou, VsUori, VsUohi, VsUohu, VsUya, VsUye, VsUyer, VsUyu, VsUhoi, VsUhou, VsUhohi,
        VsUhohu, VsYeu, VsYeru,
    ];

    pub const ALL_CON_SEQS: [ConSeq; 29] = [
        CsB, CsC, CsCh, CsD, CsDd, CsDz, CsG, CsGh, CsGi, CsGin, CsK, CsKh, CsL, CsM, CsN, CsNg,
        CsNgh, CsNh, CsP, CsPh, CsQ, CsQu, CsR, CsS, CsT, CsTh, CsTr, CsV, CsX,
    ];
}
pub use data::{ALL_CON_SEQS, ALL_VOWEL_SEQS, CSEQ_LIST, VSEQ_LIST};

pub fn lookup_vseq(
    v1: Option<VnLexiName>,
    v2: Option<VnLexiName>,
    v3: Option<VnLexiName>,
) -> Option<VowelSeq> {
    let key = [v1, v2, v3];
    for (idx, info) in VSEQ_LIST.iter().enumerate() {
        if info.v == key {
            return Some(ALL_VOWEL_SEQS[idx]);
        }
    }
    None
}

pub fn lookup_cseq(
    c1: Option<VnLexiName>,
    c2: Option<VnLexiName>,
    c3: Option<VnLexiName>,
) -> Option<ConSeq> {
    let key = [c1, c2, c3];
    for (idx, info) in CSEQ_LIST.iter().enumerate() {
        if info.c == key {
            return Some(ALL_CON_SEQS[idx]);
        }
    }
    None
}

pub fn is_valid_cv(c: Option<ConSeq>, v: Option<VowelSeq>) -> bool {
    let (Some(c), Some(v)) = (c, v) else {
        return true;
    };
    let v_info = &VSEQ_LIST[v as usize];
    if (c == ConSeq::CsGi && v_info.v[0] == Some(VnLexiName::i))
        || (c == ConSeq::CsQu && v_info.v[0] == Some(VnLexiName::u))
    {
        return false;
    }
    if c == ConSeq::CsK {
        return matches!(
            v,
            VowelSeq::VsE
                | VowelSeq::VsI
                | VowelSeq::VsY
                | VowelSeq::VsEr
                | VowelSeq::VsEo
                | VowelSeq::VsEu
                | VowelSeq::VsEru
                | VowelSeq::VsIa
                | VowelSeq::VsIe
                | VowelSeq::VsIer
                | VowelSeq::VsIeu
                | VowelSeq::VsIeru
        );
    }
    true
}

pub fn is_valid_vc(v: Option<VowelSeq>, c: Option<ConSeq>) -> bool {
    let (Some(v), Some(c)) = (v, c) else {
        return true;
    };
    if !VSEQ_LIST[v as usize].con_suffix || !CSEQ_LIST[c as usize].suffix {
        return false;
    }
    matches!(
        (v, c),
        (
            VowelSeq::VsA,
            ConSeq::CsC
                | ConSeq::CsCh
                | ConSeq::CsM
                | ConSeq::CsN
                | ConSeq::CsNg
                | ConSeq::CsNh
                | ConSeq::CsP
                | ConSeq::CsT
        ) | (
            VowelSeq::VsAr,
            ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
        ) | (
            VowelSeq::VsAb,
            ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
        ) | (
            VowelSeq::VsE,
            ConSeq::CsC
                | ConSeq::CsCh
                | ConSeq::CsM
                | ConSeq::CsN
                | ConSeq::CsNg
                | ConSeq::CsNh
                | ConSeq::CsP
                | ConSeq::CsT
        ) | (
            VowelSeq::VsEr,
            ConSeq::CsC
                | ConSeq::CsCh
                | ConSeq::CsM
                | ConSeq::CsN
                | ConSeq::CsNh
                | ConSeq::CsP
                | ConSeq::CsT
        ) | (
            VowelSeq::VsI,
            ConSeq::CsC
                | ConSeq::CsCh
                | ConSeq::CsM
                | ConSeq::CsN
                | ConSeq::CsNh
                | ConSeq::CsP
                | ConSeq::CsT
        ) | (
            VowelSeq::VsO,
            ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
        ) | (
            VowelSeq::VsOr,
            ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
        ) | (
            VowelSeq::VsOh,
            ConSeq::CsM | ConSeq::CsN | ConSeq::CsP | ConSeq::CsT
        ) | (
            VowelSeq::VsU,
            ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
        ) | (
            VowelSeq::VsUh,
            ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsT
        ) | (VowelSeq::VsY, ConSeq::CsT)
            | (
                VowelSeq::VsIe,
                ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
            )
            | (
                VowelSeq::VsIer,
                ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
            )
            | (
                VowelSeq::VsOa,
                ConSeq::CsC
                    | ConSeq::CsCh
                    | ConSeq::CsM
                    | ConSeq::CsN
                    | ConSeq::CsNg
                    | ConSeq::CsNh
                    | ConSeq::CsP
                    | ConSeq::CsT
            )
            | (
                VowelSeq::VsOab,
                ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsT
            )
            | (VowelSeq::VsOe, ConSeq::CsN | ConSeq::CsT)
            | (VowelSeq::VsUa, ConSeq::CsN | ConSeq::CsNg | ConSeq::CsT)
            | (VowelSeq::VsUar, ConSeq::CsN | ConSeq::CsNg | ConSeq::CsT)
            | (
                VowelSeq::VsUe,
                ConSeq::CsC | ConSeq::CsCh | ConSeq::CsN | ConSeq::CsNh
            )
            | (
                VowelSeq::VsUer,
                ConSeq::CsC | ConSeq::CsCh | ConSeq::CsN | ConSeq::CsNh
            )
            | (
                VowelSeq::VsUo,
                ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
            )
            | (
                VowelSeq::VsUor,
                ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsT
            )
            | (
                VowelSeq::VsUho,
                ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
            )
            | (
                VowelSeq::VsUhoh,
                ConSeq::CsC | ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
            )
            | (
                VowelSeq::VsUy,
                ConSeq::CsC | ConSeq::CsCh | ConSeq::CsN | ConSeq::CsNh | ConSeq::CsP | ConSeq::CsT
            )
            | (
                VowelSeq::VsYe,
                ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsP | ConSeq::CsT
            )
            | (
                VowelSeq::VsYer,
                ConSeq::CsM | ConSeq::CsN | ConSeq::CsNg | ConSeq::CsT
            )
            | (VowelSeq::VsUye, ConSeq::CsN | ConSeq::CsT)
            | (VowelSeq::VsUyer, ConSeq::CsN | ConSeq::CsT)
    )
}

pub fn is_valid_cvc(c1: Option<ConSeq>, v: Option<VowelSeq>, c2: Option<ConSeq>) -> bool {
    let Some(v_seq) = v else {
        return c1.is_none() || c2.is_some();
    };
    if c1.is_none() {
        return is_valid_vc(Some(v_seq), c2);
    }
    if c2.is_none() {
        return is_valid_cv(c1, Some(v_seq));
    }
    let ok_cv = is_valid_cv(c1, Some(v_seq));
    let ok_vc = is_valid_vc(Some(v_seq), c2);
    if ok_cv && ok_vc {
        return true;
    }
    if !ok_vc {
        if c1 == Some(ConSeq::CsQu)
            && v_seq == VowelSeq::VsY
            && matches!(c2, Some(ConSeq::CsN | ConSeq::CsNh))
        {
            return true;
        }
        if c1 == Some(ConSeq::CsGi)
            && matches!(v_seq, VowelSeq::VsE | VowelSeq::VsEr)
            && matches!(c2, Some(ConSeq::CsN | ConSeq::CsNg))
        {
            return true;
        }
    }
    false
}
