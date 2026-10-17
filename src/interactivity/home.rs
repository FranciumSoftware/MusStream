use crate::db;
use crate::db::MusicsDisplayed;
pub fn get_discover(db: &db::DbManager) -> Vec<MusicsDisplayed> {
    match db::musics::get_random_musics(db, 5) {
        Ok(musics) => musics,
        Err(_) => Vec::new(),
    }
}
