use super::*;

fn row(name: &str, service: &str) -> Row {
    Row {
        name: name.to_owned(),
        service: service.to_owned(),
        icon: None,
        updated: String::new(),
        secret: None,
    }
}

#[test]
fn entries_of_one_service_form_one_group() {
    let rows = [
        row("alone", ""),
        row("also alone", ""),
        row("work", "GitHub"),
        row("home", "github"),
        row("bank", "Bank"),
    ];
    let sizes: Vec<usize> = groups(&rows).map(<[Row]>::len).collect();
    assert_eq!(sizes, [1, 1, 2, 1]);
}

#[test]
fn counts_are_worded() {
    assert_eq!(count_label(1), "1 entry");
    assert_eq!(count_label(12), "12 entries");
}
