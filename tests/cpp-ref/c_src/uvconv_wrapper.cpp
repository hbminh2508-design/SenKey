// SenKey - Isolated C++ Reference Wrapper over unmodified upstream UVConverter 1.1.3b
// Uses namespace + C-symbol macro prefixing so both x-unikey and uvconv link cleanly.
// SPDX-License-Identifier: GPL-3.0-or-later

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <ctype.h>
#include <stdint.h>

#define VnConvert uvconv_ref_VnConvert
#define VnFileConvert uvconv_ref_VnFileConvert
#define VnConvErrMsg uvconv_ref_VnConvErrMsg
#define VnConvSetOptions uvconv_ref_VnConvSetOptions
#define VnConvGetOptions uvconv_ref_VnConvGetOptions
#define VnConvResetOptions uvconv_ref_VnConvResetOptions
#define CharsetIdMap uvconv_ref_CharsetIdMap
#define CharsetCount uvconv_ref_CharsetCount
#define VnCharsetLibObj uvconv_ref_VnCharsetLibObj
#define VnConvGlobalOptions uvconv_ref_VnConvGlobalOptions
#define SingleByteTables uvconv_ref_SingleByteTables
#define DoubleByteTables uvconv_ref_DoubleByteTables
#define UnicodeTable uvconv_ref_UnicodeTable
#define VIQRTable uvconv_ref_VIQRTable
#define UnicodeComposite uvconv_ref_UnicodeComposite
#define WinCP1258 uvconv_ref_WinCP1258
#define WinCP1258Pre uvconv_ref_WinCP1258Pre
#define StdVnNoTone uvconv_ref_StdVnNoTone
#define ErrTable uvconv_ref_ErrTable
#define SgCharsets uvconv_ref_SgCharsets
#define DbCharsets uvconv_ref_DbCharsets
#define LoVowel uvconv_ref_LoVowel
#define HiVowel uvconv_ref_HiVowel
#define VIQRTones uvconv_ref_VIQRTones
#define VIQREscapes uvconv_ref_VIQREscapes

namespace uvconv_ns {

#include "stdafx.cpp"
#include "byteio/byteio.cpp"
#include "data.cpp"
#include "pattern.cpp"
#include "charset.cpp"
#include "error.cpp"
#include "convert.cpp"

} // namespace uvconv_ns

extern "C" {

int uv_ref_convert(
    int in_charset,
    int out_charset,
    const unsigned char *input,
    int in_len,
    unsigned char *output,
    int *out_len,
    int viqr_mixed,
    int viqr_esc,
    int to_upper,
    int to_lower,
    int remove_tone
) {
    uvconv_ns::VnConvOptions opt;
    uvconv_ns::VnConvResetOptions(&opt);
    opt.viqrMixed = viqr_mixed;
    opt.viqrEsc = viqr_esc;
    opt.toUpper = to_upper;
    opt.toLower = to_lower;
    opt.removeTone = remove_tone;
    uvconv_ns::VnConvSetOptions(&opt);

    int ilen = in_len;
    int olen = *out_len;
    int rc = uvconv_ns::VnConvert(
        in_charset,
        out_charset,
        const_cast<unsigned char *>(input),
        output,
        &ilen,
        &olen
    );
    *out_len = olen;
    return rc;
}

} // extern "C"
