//! What is kept, and what goes.

use phone_pictures::Use;
use phone_views::Mood;

use crate::support::{DAY, HOUR, name, sizes};
use crate::world::World;

#[test]
fn after_a_start_every_row_has_its_face_before_any_computer_is_there() {
    let mut world = World::good(1, 100);
    world.around = 100;
    world.want();
    world.up(0);
    world.all_ends();
    let (rows, work) = (world.rows.clone(), world.work);
    world.around = 5;
    world.down(0);
    world.start_anew();
    assert_eq!(world.rows, rows);
    assert!(world.is_idle());
    assert_eq!(world.work.calls, work.calls);
}

#[test]
fn what_nobody_needs_goes_after_14_days_and_only_when_the_app_leaves() {
    let mut world = World::good(1, 100);
    world.around = 2;
    world.want();
    world.up(0);
    world.all_ends();
    // The five in the middle are far away now, but their rows still have a face.
    world.middle = 0;
    world.want();
    world.all_ends();
    assert_eq!(world.folder.len(), 5 + 3);
    world.back();
    world.front();
    assert_eq!(world.work.deleted, 0);

    world.wait(14 * DAY + HOUR);
    assert!(world.face(50, Use::Dock).file.is_some());
    assert_eq!(world.work.deleted, 0);
    world.back();
    assert_eq!(world.work.deleted, 5);
    // Their names were taken back first, and the color is still known.
    let face = world.face(50, Use::Dock);
    assert_eq!(
        (face.file, face.color),
        (None, Some(world.look(50).color()))
    );
    assert!((0..3).all(|fonso| world.face(fonso, Use::Dock).file.is_some()));
}

#[test]
fn a_picture_that_was_needed_until_now_is_not_old() {
    let mut world = World::good(1, 1);
    world.want();
    world.up(0);
    world.all_ends();
    world.wait(20 * DAY);
    world.moods[0] = Mood::Working;
    world.want();
    world.all_ends();
    world.back();
    assert_eq!((world.folder.len(), world.work.deleted), (2, 0));
}

#[test]
fn beyond_24_megabytes_the_oldest_goes_and_never_what_is_needed() {
    let mut world = World::good(1, 60);
    // 792 pixels, so one has 2.5 MB, and nine are 22.6 MB.
    world.change_sizes(sizes(12.0));
    world.around = 0;
    for middle in 0..12 {
        world.middle = middle;
        world.want();
        world.up(0);
        world.all_ends();
        world.wait(1);
    }
    world.back();
    assert_eq!((world.folder.len(), world.work.deleted), (9 + 1, 2));
    let has_face = |fonso| world.face(fonso, Use::Dock).file.is_some();
    assert!(!has_face(0) && !has_face(1) && (2..12).all(has_face));

    // Twenty that are needed stay, however large they are.
    world.around = 10;
    world.middle = 20;
    world.front();
    world.want();
    world.all_ends();
    world.back();
    assert_eq!(world.folder.len(), 21);
    assert!((10..31).all(|fonso| world.face(fonso, Use::Dock).file.is_some()));
}

#[test]
fn of_the_genomes_the_256_used_last_stay() {
    let mut world = World::good(1, 400);
    world.around = 5;
    world.up(0);
    for middle in (5..400).step_by(5) {
        world.middle = middle;
        world.want();
        world.all_ends();
    }
    assert_eq!(world.store.len(), 256);
    let kept = |fonso: usize| world.store.contains_key(&world.look(fonso).fingerprint());
    assert!((0..140).all(|fonso| !kept(fonso)));
    assert!((150..400).all(kept));
    // The pictures and the colors are still there.
    assert!((0..400).all(|fonso| world.face(fonso, Use::Dock).color.is_some()));
}

#[test]
fn more_wanted_genomes_than_there_is_room_for_come_to_rest_all_the_same() {
    let mut world = World::good(2, 300);
    world.around = 300;
    world.want();
    world.up(0);
    world.up(1);
    world.all_ends();
    assert_eq!((world.work.drawings, world.work.calls), (300, 75));
    assert_eq!(world.store.len(), 256);
    // The first ones of the list have theirs in the store.
    assert!(world.store.contains_key(&world.look(150).fingerprint()));
    world.comes_to_rest();
}

#[test]
fn clearing_leaves_what_a_row_shows_and_the_others_come_again() {
    let mut world = World::good(1, 30);
    world.around = 30;
    world.want();
    world.up(0);
    world.all_ends();
    assert_eq!((world.folder.len(), world.store.len()), (30, 30));
    world.around = 1;
    world.middle = 10;
    world.want();
    world.clear();
    assert_eq!((world.folder.len(), world.work.deleted), (3, 27));
    assert!((9..12).all(|fonso| world.face(fonso, Use::Dock).file.is_some()));
    let face = world.face(20, Use::Dock);
    assert_eq!(
        (face.file, face.color),
        (None, Some(world.look(20).color()))
    );

    // Those that stood on the screen aren't drawn again, and the others are fetched like new ones.
    let drawings = world.work.drawings;
    world.around = 30;
    world.want();
    world.all_ends();
    assert_eq!(world.work.drawings, drawings + 27);
    assert_eq!((world.folder.len(), world.store.len()), (30, 27));
}

/// Counts work on the folder and the files' bytes, never on time: while the call page is open its large file is in `needed`;
/// once the page is closed, the next tidying takes it first and without waiting for age or the 24 MB budget, leaving older
/// small files alone when its bytes already bring the total under the budget.
#[test]
fn an_unneeded_large_call_picture_is_the_first_to_go_on_tidying() {
    let mut world = World::good(1, 100);
    world.change_sizes(phone_pictures::Sizes {
        sheet: 288,
        ..sizes(3.0)
    });
    world.around = 0;
    world.middle = 0;
    // 75 sheet pictures at 288 pixels (331,784 bytes each), plus Fonso 0's dock picture at 198 pixels (156,824 bytes),
    // come to 25,040,624 bytes: below 24 MiB (25,165,824 bytes), so no small file is tidied away for size.
    world.page = (1..76).map(|i| (i, Use::Sheet)).collect();
    world.want();
    world.up(0);
    world.all_ends();
    world.page.clear();
    world.wait(10);
    world.want();
    world.all_ends();

    let filler_names: Vec<String> = (1..76)
        .map(|i| name(world.look(i), Mood::Neutral, Use::Sheet, &world.sizes))
        .collect();
    assert!(
        filler_names
            .iter()
            .all(|file| world.folder.contains_key(file))
    );

    // Open the call page on Fonso 76 and draw its 750-pixel picture (2,250,008 bytes), the newest file in the folder.
    world.page = vec![(76, Use::Call)];
    world.wait(10);
    world.want();
    world.all_ends();
    let call_file = name(world.look(76), Mood::Neutral, Use::Call, &world.sizes);
    assert!(world.folder.contains_key(&call_file));
    assert!(world.shows(76, Use::Call, world.look(76), Mood::Neutral));

    // While the call page is open, the large file is needed and survives tidying even over the byte budget. Small
    // unneeded files around it go instead: 27,290,632 - 25,165,824 = 2,124,808 bytes over, and seven of them cover it.
    world.back();
    assert!(world.folder.contains_key(&call_file));
    assert_eq!(world.work.deleted, 7);

    // Closing the call page doesn't delete the file behind the person's eyes while the app stays in the front.
    world.front();
    world.page.clear();
    world.want();
    assert_eq!(world.face(76, Use::Call), phone_pictures::Face::default());
    assert!(world.folder.contains_key(&call_file));

    // On the next leaving of the front, the large file is the first to go — before every older unneeded small file. Its
    // 2,250,008 bytes bring the folder back under 24 MiB, so not one of the 68 small files goes with it.
    world.back();
    assert!(!world.folder.contains_key(&call_file));
    assert_eq!(world.work.deleted, 7 + 1);
    let small_left = filler_names
        .iter()
        .filter(|file| world.folder.contains_key(*file))
        .count();
    assert_eq!(small_left, 75 - 7);
    assert!(world.folder.contains_key(&name(
        world.look(0),
        Mood::Neutral,
        Use::Dock,
        &world.sizes
    )));
}

#[test]
fn clearing_leaves_a_large_picture_only_while_its_page_needs_it() {
    for place in [Use::Call, Use::Look] {
        let mut world = World::good(1, 2);
        world.want();
        world.up(0);
        world.all_ends();
        world.page = vec![(1, place)];
        world.want();
        world.all_ends();
        let file = name(world.look(1), Mood::Neutral, place, &world.sizes);
        assert!(world.folder.contains_key(&file));

        world.clear();
        assert!(world.folder.contains_key(&file));

        // Leaving the page is enough: it goes long before the smaller ones would.
        world.page.clear();
        world.want();
        assert!(world.folder.contains_key(&file));
        world.back();
        assert!(!world.folder.contains_key(&file), "{place:?}");
    }
}
