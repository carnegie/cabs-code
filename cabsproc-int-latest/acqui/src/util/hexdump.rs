pub fn hexdump(buf: &[u8]) {
    fn hex(buf: &mut [u8], mut val: usize, digits: usize) {
        for i in 0 .. digits {
            let tmp = (val & 0xf) as u8;
            buf[digits - i - 1] = tmp + if tmp < 10 { b'0' } else { b'a' - 10 };
            val >>= 4;
        }
    }

    let mut out = [b' '; 77]; // buffer filled with spaces

    for (i, &v) in buf.iter().enumerate() {
        let col = i % 16;
        if col == 0 {
            for out_c in out.iter_mut() {
                *out_c = b' ';
            }
            hex(&mut out, i, 8);
            out[60] = b'|'; 
        }

        let pos = 10 + col / 8 + col * 3;
        hex(&mut out[pos ..], v as usize, 2);

        if (b' '..=b'~').contains(&v) {
            out[61 + col] = v;
        } else {
            out[61 + col] = b'.';
        }

        if col == 15 {
            println!("{}|", ::std::str::from_utf8(&out[..]).unwrap());
        }
    }

    if !buf.len().is_multiple_of(16) {
        let len = out.len() - 16 + buf.len() % 16;
        println!("{}|", ::std::str::from_utf8(&out[.. len]).unwrap());
    }
}
