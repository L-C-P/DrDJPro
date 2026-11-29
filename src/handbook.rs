//! Offline chapters for the native handbook reader.
use crate::AppWindow;
use slint::{ModelRc, SharedString, VecModel};
use std::rc::Rc;

include!(concat!(env!("OUT_DIR"), "/handbook-de.rs"));
mod spanish {
    include!(concat!(env!("OUT_DIR"), "/handbook-es.rs"));
}
mod english {
    include!(concat!(env!("OUT_DIR"), "/handbook-en.rs"));
}

/// Connect the native chapter selector to the same text as the Windows help page.
pub fn wire(ui: &AppWindow, language: crate::language::Language) {
    let chapters = match language {
        crate::language::Language::German => CHAPTERS,
        crate::language::Language::English => english::CHAPTERS,
        crate::language::Language::Spanish => spanish::CHAPTERS,
    };
    let titles: Vec<SharedString> = chapters.iter().map(|(title, _)| (*title).into()).collect();
    ui.set_handbook_titles(ModelRc::from(Rc::new(VecModel::from(titles))));
    ui.on_handbook_text(move |index| {
        chapters
            .get(index as usize)
            .map(|(_, body)| (*body).into())
            .unwrap_or_default()
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use slint::Model;

    #[test]
    fn native_reader_provides_the_text_of_each_selected_chapter() {
        i_slint_backend_testing::init_no_event_loop();
        let ui = AppWindow::new().unwrap();
        wire(&ui, crate::language::Language::German);
        let titles = ui.get_handbook_titles();
        assert_eq!(titles.row_count(), CHAPTERS.len());
        for (index, &(title, text)) in CHAPTERS.iter().enumerate() {
            assert_eq!(titles.row_data(index).unwrap().as_str(), title);
            assert_eq!(ui.invoke_handbook_text(index as i32).as_str(), text);
            assert!(!text.trim().is_empty());
        }
        assert!(ui.invoke_handbook_text(-1).is_empty());
    }
}
