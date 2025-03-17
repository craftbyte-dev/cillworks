use cillworks::boat::Boat;
use cillworks::chamber::Chamber;
use cillworks::packing;

fn broad() -> Chamber {
    // a broad lock, 72 ft by 14 ft 3 in
    let mut c = Chamber::new("Broad", 21.95, 4.34, 2.4);
    c.cill = 1.5;
    c
}

fn kind(k: &str) -> Boat {
    Boat::of_kind(k).unwrap()
}

#[test]
fn two_narrowboats_side_by_side() {
    let boats = vec![kind("narrowboat"), kind("narrowboat")];
    let p = packing::pack(&broad(), &boats, false);
    assert_eq!(p.lanes.len(), 2);
    assert!(p.left.is_empty());
    assert_eq!(p.placed().len(), 2);
    // a third has nowhere to go
    let boats = vec![kind("narrowboat"), kind("narrowboat"), kind("narrowboat")];
    let p = packing::pack(&broad(), &boats, false);
    assert_eq!(p.left, vec![2]);
}

#[test]
fn short_boats_go_end_to_end() {
    let little = Boat::new("Narrow cruiser", 9.0, 2.0, 0.6, 0.5);
    let boats = vec![little.clone(), little.clone(), kind("narrowboat")];
    let p = packing::pack(&broad(), &boats, false);
    assert!(p.left.is_empty(), "{p:?}");
    // the narrowboat has a lane and the two cruisers share the other
    assert_eq!(p.lanes, vec![vec![2], vec![0, 1]]);
    // going down with a long cill the narrowboat no longer goes in at all, and the
    // cruisers lie side by side
    let mut c = broad();
    c.cill = 4.0;
    let p = packing::pack(&c, &boats, true);
    assert_eq!(p.lanes, vec![vec![0], vec![1]]);
    assert_eq!(p.left, vec![2], "{p:?}");
    // a beamy cruiser leaves no room beside her for a narrowboat
    let boats = vec![kind("cruiser"), kind("cruiser"), kind("narrowboat")];
    let p = packing::pack(&broad(), &boats, false);
    assert_eq!(p.lanes, vec![vec![0, 1]]);
    assert_eq!(p.left, vec![2]);
}

#[test]
fn a_widebeam_has_the_chamber_to_herself() {
    let boats = vec![kind("narrowboat"), kind("widebeam")];
    let p = packing::pack(&broad(), &boats, false);
    // the widebeam is placed first, being widest, and the narrowboat waits
    assert_eq!(p.lanes, vec![vec![1]]);
    assert_eq!(p.left, vec![0]);
}

#[test]
fn taking_boats_from_a_queue() {
    let queue = vec![
        kind("narrowboat"),
        kind("widebeam"),
        kind("narrowboat"),
        kind("cruiser"),
    ];
    // the widebeam cannot share, so the narrowboat behind her goes in with the first
    assert_eq!(packing::from_queue(&broad(), &queue, false, 3), vec![0, 2]);
    // looking only one boat back, the first goes alone
    assert_eq!(packing::from_queue(&broad(), &queue, false, 1), vec![0]);
    // a boat at the front that fits nowhere holds the queue
    let narrow = Chamber::new("Narrow", 21.95, 2.29, 2.0);
    let queue = vec![kind("widebeam"), kind("narrowboat")];
    assert!(packing::from_queue(&narrow, &queue, false, 3).is_empty());
    assert_eq!(packing::saved(&[2, 1, 2, 3]), 4);
}
