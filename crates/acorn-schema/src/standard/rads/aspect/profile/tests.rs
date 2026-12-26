use super::*;
use crate::standard::rads::aspect::Autonomy;
use crate::TechnologyReadinessLevel;
use strum::IntoEnumIterator;

#[test]
fn test_aspect_levels_leave_out_what_is_not_stated() {
    assert!(AspectFramework::default().levels().is_empty());
    let aspect = AspectFramework::init()
        .autonomy(Autonomy::Manual)
        .maturity(TechnologyReadinessLevel::MissionCapable)
        .portability(SoftwarePortability::AutomatedInstaller)
        .build();
    let levels: Vec<String> = aspect.levels().iter().map(|level| format!("{}: {level}", level.attribute)).collect();
    let expected = [
        "Autonomy: Manual (0 of 5)",
        "Portability: Automated installer (4 of 5)",
        "Maturity: Proven (5 of 5, TRL 9)",
    ];
    assert_eq!(levels, expected);
    let meanings: Vec<&str> = aspect.levels().iter().map(|level| level.meaning).collect();
    let expected = [
        Autonomy::Manual.meaning(),
        SoftwarePortability::AutomatedInstaller.meaning(),
        Maturity::Proven.meaning(),
    ];
    assert_eq!(meanings, expected);
}
#[test]
fn test_aspect_quarters_keep_a_margin_and_lie_apart() {
    let radius = i64::from(AspectAttribute::DISC_RADIUS);
    let view = format!("-{radius} -{radius} {0} {0}", radius * 2);
    assert_eq!(AspectAttribute::VIEW_BOX, view);
    let highest = u64::from(AspectAttribute::HIGHEST) * 10;
    let mut places = Vec::new();
    for attribute in AspectAttribute::iter() {
        assert_eq!(attribute.quarter(0), None, "{attribute} is empty at level 0");
        let quarter = attribute.quarter(highest).unwrap_or_default();
        assert!(quarter.contains("A100 100 "), "{attribute} stops short of the edge: {quarter}");
        assert_eq!(attribute.quarter(u64::MAX), Some(quarter), "no level is higher");
        assert!(!places.contains(&attribute.direction()), "{attribute} has a quarter of its own");
        places.push(attribute.direction());
    }
}
