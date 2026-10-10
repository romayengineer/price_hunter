//! Auto-scrape session: drives a listing page to completion, persisting each
//! batch of newly detected products to a JSON file and to PocketBase as the
//! scrape progresses.
//!
//! One reason to change per submodule: `lifecycle` owns the browser guard +
//! launch/quit, `drive` owns navigation + strategy + growth callbacks.

mod drive;
mod lifecycle;

pub use lifecycle::auto_scrape;
