use crate::util::rate::Rate;


pub fn rate_to_fact_mult(rate: Rate) -> (i16, i16) {
    let (num, den) = (rate.num as i32, rate.den as i32); // HACK

    let (f, m) = if num >= den {
        if den == 1 {
            (num, 1)  // x/1 Hz --> (+,+)
        } else {
            (num, den)
        }    
    } else if num == 1 {
        (-den, 1)
    } else {
        (-den, num)
    };

    /*while f >= 10_000 {
        f /= 10;
        m *= 10;
    }
    while f < 1000 {
        f /= 10;
        m *= 10
    }*/
    (f as i16, m as i16)
}
/*    if rate.num == 1 {
        (-(rate.den as i16), 1)      // FIXME why special case ?
    } else {
        let mut fact = rate.num as i16;
        let mut mult = if fact >= 1000 {
            1
        } else {
            -1
        };  // ???
        while fact >= 10000 {
            fact /= 10;
            mult *= 10;
        }
        while fact < 1000 {
            fact *= 10;
            mult *= 10;
        }
        (fact, mult)
    }
}*/

#[test]
fn test_rate_to_bin() {
    let rate = Rate::from_freq(100);
    let (f, m)  = rate_to_fact_mult(rate);
    println!("{rate:?} -> {f} {m}");

}
