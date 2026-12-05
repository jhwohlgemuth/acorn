use crate::software::SoftwareTab;

#[test]
fn test_software_tab_defaults_to_overview() {
    assert_eq!(SoftwareTab::from(""), SoftwareTab::Overview);
    assert_eq!(SoftwareTab::from("#content-main"), SoftwareTab::Overview);
}
#[test]
fn test_software_tab_parses_fragments() {
    assert_eq!(SoftwareTab::from("#big-o"), SoftwareTab::BigO);
    assert_eq!(SoftwareTab::from("quality"), SoftwareTab::Quality);
    assert_eq!(SoftwareTab::BigO.fragment(), "big-o");
    assert_eq!(SoftwareTab::Overview.fragment(), "");
}
