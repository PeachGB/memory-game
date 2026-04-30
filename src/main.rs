// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::error::Error;

use slint::Model;

slint::include_modules!();

fn check_if_pair_is_solved(
    main_window: &mut MainWindow,
    tiles_model: std::rc::Rc<slint::VecModel<TileData>>,
) {
    let main_window_weak = main_window.as_weak();
    main_window.on_check_if_pair_is_solved(move || {
        let mut flipped_tiles = tiles_model
            .iter()
            .enumerate()
            .filter(|(_, tile)| tile.image_visible && !tile.solved);
        if let (Some((t1_idx, mut t1)), Some((t2_idx, mut t2))) =
            (flipped_tiles.next(), flipped_tiles.next())
        {
            let pair = t1 == t2;
            if pair {
                t1.solved = true;
                t2.solved = true;
                tiles_model.set_row_data(t1_idx, t1);
                tiles_model.set_row_data(t2_idx, t2);
            } else {
                let main_window = main_window_weak.unwrap();
                main_window.set_disabled_tiles(true);
                let tiles_model = tiles_model.clone();
                slint::Timer::single_shot(std::time::Duration::from_secs(1), move || {
                    main_window.set_disabled_tiles(false);
                    t1.image_visible = false;
                    t2.image_visible = false;

                    tiles_model.set_row_data(t1_idx, t1);
                    tiles_model.set_row_data(t2_idx, t2);
                });
            }
        }
    });
}

fn main() -> Result<(), Box<dyn Error>> {
    use slint::Model;
    let mut main_window = MainWindow::new()?;
    let mut tiles: Vec<TileData> = main_window.get_memory_tiles().iter().collect();

    tiles.extend(tiles.clone());

    use rand::seq::SliceRandom;
    let mut rng = rand::rng();
    tiles.shuffle(&mut rng);

    let tiles_model = std::rc::Rc::new(slint::VecModel::from(tiles));

    main_window.set_memory_tiles(tiles_model.clone().into());

    check_if_pair_is_solved(&mut main_window, tiles_model);

    main_window.run()?;
    Ok(())
}
