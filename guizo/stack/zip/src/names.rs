// Copyright 2026 Caio Figueirôa
// SPDX-License-Identifier: Apache-2.0

//! The names of entries: which are safe, and what their bytes mean.

/// The characters of the bytes 128 to 255 in code page 437, the one of the first PCs. A name that does not say that it
/// is UTF-8 is in it.
const CODE_PAGE_437: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

/// The text of a name, or nothing if it says that it is UTF-8 and is not.
pub(crate) fn decode(bytes: &[u8], is_utf8: bool) -> Option<String> {
    if is_utf8 || bytes.is_ascii() {
        return std::str::from_utf8(bytes).ok().map(str::to_string);
    }
    let high: Vec<char> = CODE_PAGE_437.chars().collect();
    Some(bytes.iter().map(|&byte| if byte < 128 { char::from(byte) } else { high[usize::from(byte) - 128] }).collect())
}

/// Whether a name stays below the folder that it is unpacked in, on every system, and is one that a person can read as
/// it is. A folder ends in one `/`.
pub(crate) fn is_safe(name: &str) -> bool {
    let path = name.strip_suffix('/').unwrap_or(name);
    // A colon is a drive or a hidden stream of a file on Windows.
    !path.contains(['\\', ':'])
        && !path.chars().any(char::is_control)
        && path.split('/').all(|part| !part.is_empty() && part != "." && part != "..")
}
