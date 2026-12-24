use super::*;

#[test]
fn the_styles_are_distinct() {
    let all = [
        title(),
        dim(),
        bar(),
        done(),
        chosen(),
        error(),
        cursor(),
        code(),
    ];
    for (i, a) in all.iter().enumerate() {
        for b in &all[i + 1..] {
            assert_ne!(a, b);
        }
    }
}
