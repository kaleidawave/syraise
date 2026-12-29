pub mod emit;
#[cfg(feature = "emit-string")]
pub mod emit_string;
pub mod syntax;

pub use proc_macro2::{Delimiter, TokenStream, TokenTree};
pub use syntax::{
	Attribute, AttributeValue, Attributes, Constraint, Enum, Field, Fields, Generics, Item, Name,
	Publicity, Struct, Type, parse_item,
};

#[unsafe(no_mangle)]
pub fn parse_item_test(a: &str) -> Result<String, String> {
	match str::parse::<Item>(a) {
		Ok(item) => match item {
			Item::Struct(value) => Ok(format!("{value:#?}").replace("    ", "\t")),
			Item::Enum(value) => Ok(format!("{value:#?}").replace("    ", "\t")),
		},
		Err(err) => Err(format!("err: {err:?}")),
	}
}

impl Generics {
	pub fn names_and_constraints(&mut self) -> &mut [(String, Constraint)] {
		fn parse(stream: TokenStream) -> Vec<(String, Constraint)> {
			let mut inner = stream.into_iter();
			let mut vec = Vec::new();
			while let Some(initial) = inner.next() {
				let proc_macro2::TokenTree::Ident(initial) = initial else {
					panic!();
				};
				let initial = initial.to_string();
				let mut constraint = TokenStream::new();
				if let Some(proc_macro2::TokenTree::Punct(punct)) = inner.next() {
					if punct.as_char() == ':' {
						let mut depth: u8 = 0;
						for token in inner.by_ref() {
							if let proc_macro2::TokenTree::Punct(ref punct) = token {
								depth = match punct.as_char() {
									'<' => depth + 1,
									'>' => depth.saturating_sub(1),
									',' if depth == 0 => {
										break;
									}
									_ => depth,
								};
							}
							constraint.extend(std::iter::once(token));
						}
					} else {
						assert_eq!(punct.as_char(), ',');
					}
				}
				vec.push((initial, Constraint(constraint)));
			}
			vec
		}

		if let Generics::Unprocessed(stream) = self {
			*self = Generics::Processed(parse(std::mem::take(stream)));
		}
		match *self {
			Generics::Unprocessed(_) => unreachable!(),
			Generics::Processed(ref mut owned) => owned,
		}
	}
}

pub fn add_constraint<N>(field: &Field<N>, _constraint: &str, generics: &mut Generics) {
	fn matches(token: &TokenTree, m: &[(String, Constraint)], f: &mut u32) {
		if let TokenTree::Ident(ident) = token {
			let name = ident.to_string();
			if let Some(position) = m.iter().position(|(name1, _)| name == *name1) {
				*f |= 0b1 << position;
			}
		}
		// TODO group etc
	}

	let generics = generics.names_and_constraints();
	if generics.is_empty() {
		return;
	}
	let mut f: u32 = 0;
	for token in field.r#type.0.clone() {
		matches(&token, generics, &mut f);
	}
	for (position, (_, _constraints)) in generics.iter().enumerate() {
		if f & (0b1 << position) != 0 {
			// TODO and not already constrained
			// constraints.push("+")
			// constraints.push(constraint)
		}
	}
}

pub enum EitherField<'a> {
	Unnamed(&'a Field<()>),
	Named(&'a Field<String>),
}

impl<'a> EitherField<'a> {
	pub fn name(&self) -> Option<&str> {
		match self {
			EitherField::Unnamed(_field) => None,
			EitherField::Named(field) => Some(&field.name),
		}
	}

	pub fn r#type(&self) -> &Type {
		match self {
			EitherField::Unnamed(field) => &field.r#type,
			EitherField::Named(field) => &field.r#type,
		}
	}
}

#[derive(Clone, Copy, Debug)]
pub enum FieldsRef<'a> {
	Unit,
	Unnamed(&'a [Field<()>]),
	Named(&'a [Field<String>]),
}

impl<'a> From<&'a Fields> for FieldsRef<'a> {
	fn from(fields: &'a Fields) -> Self {
		match fields {
			Fields::Unit => FieldsRef::Unit,
			Fields::Unnamed(fields) => FieldsRef::Unnamed(fields),
			Fields::Named(fields) => FieldsRef::Named(fields),
		}
	}
}

impl<'a> IntoIterator for FieldsRef<'a> {
	type Item = EitherField<'a>;
	type IntoIter = FieldsRefIter<'a>;

	fn into_iter(self) -> Self::IntoIter {
		match self {
			FieldsRef::Unit => FieldsRefIter::Unit,
			FieldsRef::Unnamed(field) => FieldsRefIter::Unnamed(field.iter()),
			FieldsRef::Named(field) => FieldsRefIter::Named(field.iter()),
		}
	}
}

pub enum FieldsRefIter<'a> {
	Unit,
	Unnamed(std::slice::Iter<'a, Field<()>>),
	Named(std::slice::Iter<'a, Field<String>>),
}

impl<'a> Iterator for FieldsRefIter<'a> {
	type Item = EitherField<'a>;

	fn next(&mut self) -> Option<Self::Item> {
		match self {
			FieldsRefIter::Unit => None,
			FieldsRefIter::Unnamed(iter) => iter.next().map(EitherField::Unnamed),
			FieldsRefIter::Named(iter) => iter.next().map(EitherField::Named),
		}
	}
}

/// TODO attributes
#[derive(Debug)]
pub enum Structure<'a> {
	Single {
		name: &'a str,
		attributes: &'a [Attribute],
		fields: FieldsRef<'a>,
	},
	Parent {
		parent: &'a str,
		name: &'a str,
		attributes: (&'a [Attribute], &'a [Attribute]),
		fields: FieldsRef<'a>,
	},
}

impl<'a> Structure<'a> {
	// TODO cfg emit_string
	pub fn full_name(&self) -> String {
		match self {
			Self::Single { name, .. } => name.to_owned().to_string(),
			Self::Parent { parent, name, .. } => format!("{parent}::{name}"),
		}
	}

	pub fn name(&self) -> String {
		match self {
			Self::Single { name, .. } | Self::Parent { name, .. } => name.to_owned().to_string(),
		}
	}

	pub fn fields(&self) -> FieldsRef<'a> {
		match self {
			Structure::Single { fields, .. } | Structure::Parent { fields, .. } => *fields,
		}
	}
}
