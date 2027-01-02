use super::*;

#[test]
fn a_narrow_page_stacks_its_columns() {
    assert_eq!(split(MIN_TWO_COLUMNS - 1.0, false), None);
    assert_eq!(split(MIN_TWO_COLUMNS - 1.0, true), None);
}

#[test]
fn two_columns_fit_the_width_they_are_given() {
    for available in [MIN_TWO_COLUMNS, 628.0, 900.0, 2000.0] {
        for equal in [false, true] {
            let (left, right) = split(available, equal).unwrap();
            assert!(left + GAP + right <= available);
            assert!(right >= MIN_SIDE_WIDTH);
        }
    }
}
