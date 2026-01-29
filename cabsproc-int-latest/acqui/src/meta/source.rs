use std::path::Path;
use std::path::PathBuf;
use std::rc::Rc;


#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SourceFile {
	prefix: Option<Rc<Path>>,
	path: Rc<Path>
}


impl SourceFile {
	pub fn new<P: Into<PathBuf>>(path: P) -> SourceFile {
		SourceFile {
			prefix: None,
			path: path.into().into_boxed_path().into()
		}
	}



	pub fn new_old<P: Into<Rc<Path>>>(path: P) -> SourceFile {
		SourceFile {
			prefix: None,
			path: path.into()
		}
	}

	pub fn set_prefix<P: Into<Rc<Path>>>(self, prefix: P) -> SourceFile {
		SourceFile {
			prefix: Some(prefix.into()),
			path: self.path
		}
	}

	pub fn path(&self) -> &Path {
		&self.path
	}

	pub fn short_path(&self) -> &Path {
		if let Some(prefix) = self.prefix.as_ref()
			&& let Ok(path) = self.path.strip_prefix(prefix) {
				return path
			}
		self.path()
	}


	pub fn into_pos(self) -> Source {
		Source {
			file: self,
			pos: 0
		}
	}

}


#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Source {
	file: SourceFile,
	pos: u64
}

impl Source {
	pub fn new(file: SourceFile) -> Source {
		Source {
			file, pos: 0
		}
	}

	pub fn path(&self) -> &Path {
		&self.file.path
	}

	pub fn short_path(&self) -> &Path {
		self.file.short_path()
	}

	pub fn pos(&self) -> u64 {
		self.pos
	}

	pub fn inc(&mut self, offset: u64) {
		self.pos += offset;
	}
}
