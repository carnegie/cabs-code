/*
use std::io::{self, Write};

pub fn hexdump<W: Write>(writer: &mut W, buf: &[u8]) -> io::Result<()> {
    let mut b = [0u8; 80]; // buffer filled with spaces

    for (i, &v) in buf.iter().enumerate() {
        let x = format!(" {:02x}", v);
        if v >= b' ' && v <= b'~' {
            b[i % 16] = v;
        } else {
            b[i % 16] = b'.';
        }

        if i % 16 == 0 {
            // start of a new line
            let f = format!("{:08x} ", i);
            let _ = writer.write_all(f.as_bytes());
        } else if i % 16 == 8 {
            let _ = writer.write_all(b" ");
        }
        let _ = writer.write_all(x.as_bytes());

        if i % 16 == 15 {
            let _ = writer.write_all(b"  |");
            let _ = writer.write_all(&b[.. 16]);
            let _ = writer.write_all(b"|\n");
            let _ = writer.flush();
        }
    }

    let leftover = buf.len() % 16;
    if leftover > 0 {
        // for i in leftover {
        //    writer.write_all(b"   ").unwrap();   // whatever!!!!
        // }
        let pad = 16 - leftover;
        let spaces = 3 * pad + pad / 8 + 2;
        // println!(">> {} {}", leftover, spaces);
        for _ in 0..spaces {
            let _ = writer.write_all(b" ");
        }
        let _ = writer.write_all(b"|");
        let _ = writer.write_all(&b[..leftover]);
        let _ = writer.write_all(b"|\n");
        let _ = writer.flush();
    }
    Ok(())
}
*/



fn hex(buf: &mut [u8], mut val: usize, digits: usize) {
    for i in 0 .. digits {
        let tmp = (val & 0xf) as u8;
        buf[digits - i - 1] = tmp + if tmp < 10 { b'0' } else { b'a' - 10 };
        val >>= 4;
    }
}


pub fn hexdump(buf: &[u8]) {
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

    if buf.len() % 16 != 0 {
        let len = out.len() - 16 + buf.len() % 16;
        println!("{}|", ::std::str::from_utf8(&out[.. len]).unwrap());
    }
}
