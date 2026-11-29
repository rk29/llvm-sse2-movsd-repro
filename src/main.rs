use std::hint::black_box;

#[inline(never)]
fn clobber() {
    black_box(());
}

#[inline(never)]
fn expand(simple: bool, start: [f64; 3], b: [f64; 3], out: &mut [([f64; 3], [f64; 3]); 16]) {
    let mut i = 0;
    let mut cur = start;
    let mut push = |dst: [f64; 3]| {
        if (cur[0] - dst[0]) + (cur[1] - dst[1]) + (cur[2] - dst[2]) != 0.0 {
            if i == 0 {
                clobber();
            }
            out[i] = (cur, dst);
            i += 1;
            cur = dst;
        }
    };

    let [x, y, bz] = b;
    push([x, y, 0.0]);
    if simple {
        push(b);
        push([x, y, 5.0]);
        return;
    }

    let mut z = 0.0;
    while z > bz {
        z -= 5.0;
        push([x, y, z]);
        if z <= bz {
            break;
        }
        push([x, y, 0.0]);
    }
    push([x, y, 5.0]);
}

fn main() {
    let mut out = [([0.0; 3], [0.0; 3]); 16];
    expand(
        black_box(false),
        black_box([90.0, 16.0, 10.0]),
        black_box([90.0, 16.0, -25.0]),
        &mut out,
    );
    assert_eq!(out[1].0[1], 16.0, "miscompiled: {:?}", out[1]);
    println!("OK");
}
