//! Record transport mechanics: paginated listing vs cascade deletes.
//!
//! One reason to change per submodule: `paging` owns the page/per_page loop,
//! `deletes` owns related-row removal.

mod deletes;
mod paging;
