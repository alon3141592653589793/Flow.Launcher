use crate::search::Action;

pub fn run(action: &Action) {
    match action {
        Action::Open(path) => {
            let _ = open::that(path);
        }
    }
}
