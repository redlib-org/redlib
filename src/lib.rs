pub mod client;
pub mod config;
pub mod duplicates;
pub mod instance_info;
pub mod oauth;
pub mod oauth_resources;
pub mod post;
pub mod search;
pub mod server;
pub mod settings;
pub mod subreddit;
pub mod user;
pub mod utils;

#[cfg(test)]
mod test_log {
	use log::{LevelFilter, Log, Metadata, Record};
	use std::{cell::RefCell, sync::Once};

	struct Capture;

	thread_local! {
		static MESSAGES: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
	}

	impl Log for Capture {
		fn enabled(&self, _: &Metadata) -> bool {
			true
		}

		fn log(&self, record: &Record) {
			MESSAGES.with(|messages| messages.borrow_mut().push(record.args().to_string()));
		}

		fn flush(&self) {}
	}

	// Keep concurrent tests' output separate. Run the operation on this thread.
	pub fn capture(run: impl FnOnce()) -> Vec<String> {
		static INIT: Once = Once::new();
		INIT.call_once(|| {
			log::set_logger(&Capture).unwrap();
			log::set_max_level(LevelFilter::Error);
		});
		MESSAGES.with(|messages| messages.borrow_mut().clear());
		run();
		MESSAGES.with(|messages| messages.take())
	}
}
