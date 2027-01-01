// VideoPsalm inline formatting is not HTML. Keep unknown tags and literal brackets.
pub(super) fn plain(text: &str) -> String {
    let mut result = String::with_capacity(text.len());
    let mut start = 0;
    for (offset, _) in text.match_indices('<') {
        let tail = &text[offset..];
        let length = if tail.starts_with("</s>") || tail.starts_with("</i>") {
            4
        } else if tail.starts_with("<i>") {
            3
        } else if let Some(size) = tail.strip_prefix("<s") {
            let digits = size.bytes().take_while(u8::is_ascii_digit).count();
            if digits == 0 || !size[digits..].starts_with('>') {
                continue;
            }
            digits + 3
        } else {
            continue;
        };
        result.push_str(&text[start..offset]);
        start = offset + length;
    }
    result.push_str(&text[start..]);
    result
}

#[test]
fn only_known_formatting_is_removed() {
    assert_eq!(plain("<s769>Łódź\n<i>/ A / x 2</i></s>"), "Łódź\n/ A / x 2");
    assert_eq!(plain("A</s><s1076>B"), "AB");
    assert_eq!(
        plain("a < b > <s> <s1x> <b> <i x>"),
        "a < b > <s> <s1x> <b> <i x>"
    );
}
