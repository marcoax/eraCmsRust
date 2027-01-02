mod article_parents;
mod create_admin;
mod dev_users;
mod inspire;
mod install;

pub use install::Installation;

use laravel::schedule::{self, Schedule};

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.command("inspire").hourly();
}
