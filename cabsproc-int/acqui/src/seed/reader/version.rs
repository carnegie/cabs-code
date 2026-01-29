// This is just experimental - not sure if it will remain in codebase


fn dec_version(buf: &[u8]) -> Version {
    // there may be leading or trailing space(s) - not both
    // there may be a leading 'V' (or 'v')
    // one digit... one period, another digit

    for &b in &buf[.. 4] {
        if b == b' ' {
            if !start {
                // we are trailing...
            }
        }

        if b == b'V' || b == b'v' {
            if !start { return Err("Invalid code") }
            start = false;
        }
    }


    if let Some(b) = i.peek() {

    }
}







