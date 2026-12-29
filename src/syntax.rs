use proc_macro2::{Delimiter, TokenStream, TokenTree};

#[derive(Debug)]
pub enum Generics {
	Unprocessed(TokenStream),
	Processed(Vec<(String, Constraint)>),
}

type ParentDecorators = (Attributes, Publicity);

type TokenIterator = std::iter::Peekable<<TokenStream as IntoIterator>::IntoIter>;

#[derive(Debug)]
pub struct Name {
	pub name: String,
	pub generics: Option<Generics>,
}

impl Name {
	pub fn new(name: &str) -> Self {
		Self { name: name.to_owned(), generics: None }
	}

	pub fn new_with_generics(name: &str, generics: Option<Generics>) -> Self {
		let name: String = name.to_owned();
		Self { name, generics }
	}
}

/// Anything that can have a `derive` on it
/// TODO function + rename to deriveInput
#[derive(Debug)]
pub enum Item {
	Enum(Enum),
	Struct(Struct),
}

#[derive(Debug)]
pub struct Enum {
	pub attributes: Attributes,
	pub publicity: Publicity,
	pub name: Name,
	pub variants: Vec<Variant>,
}

#[derive(Debug, Default)]
pub enum Publicity {
	#[default]
	Private,
	Public(Option<TokenStream>),
}

impl Publicity {
	pub fn to_tokens(&self) -> TokenStream {
		match self {
			Self::Public(Some(_stream)) => todo!(),
			Self::Public(None) => todo!(),
			Self::Private => TokenStream::new(),
		}
	}

	pub fn to_string(&self) -> String {
		match self {
			Self::Public(Some(stream)) => format!("pub({stream}) "),
			Self::Public(None) => "pub ".to_owned(),
			Self::Private => String::new(),
		}
	}
}

#[derive(Debug)]
pub struct Type(pub TokenStream);

impl Type {
	pub fn from_str(on: &str) -> TokenStream {
		on.parse().unwrap()
	}

	pub fn to_tokens(&self) -> TokenStream {
		self.0.clone()
	}

	pub fn to_string(&self) -> String {
		self.0.to_string()
	}
}

#[derive(Debug)]
pub struct Constraint(pub TokenStream);

#[derive(Debug)]
pub struct Variant(pub Struct);

#[derive(Debug)]
pub struct Struct {
	pub attributes: Attributes,
	pub publicity: Publicity,
	pub name: Name,
	pub fields: Fields,
}

#[derive(Debug)]
pub enum Fields {
	Unit,
	Unnamed(Vec<Field<()>>),
	Named(Vec<Field<String>>),
}

#[derive(Debug)]
pub struct Field<N> {
	pub attributes: Attributes,
	pub publicity: Publicity,
	pub name: N,
	pub r#type: Type,
}

pub type Attributes = Vec<Attribute>;

#[derive(Debug, Default)]
pub enum AttributeValue {
	#[default]
	None,
	Equal(TokenStream),
	Parenthesised(TokenStream),
}

/// TODO unsafe
#[derive(Debug)]
pub struct Attribute {
	pub path: String,
	pub value: AttributeValue,
}

impl Attribute {
	pub fn name_eq(&self, is: &str) -> bool {
		self.path == is
		// let inner = self.0.clone();
		// if let Some(TokenTree::Ident(ident)) = inner.into_iter().next() {
		// 	ident == is
		// } else {
		// 	// TODO
		// 	false
		// }
	}

	pub fn get_cfg(&self) -> Option<&TokenStream> {
		if self.path == "cfg" {
			match self.value {
				AttributeValue::Parenthesised(ref inner) => Some(inner),
				_ => panic!(),
			}
		} else {
			None
		}
	}

	pub fn value(&self) -> Option<&TokenStream> {
		match self.value {
			AttributeValue::Parenthesised(ref inner) => Some(inner),
			AttributeValue::Equal(ref inner) => Some(inner),
			_ => None,
		}
	}
}

#[derive(Debug)]
pub enum ParseError {
	LexError(proc_macro2::LexError),
	ParseError(()),
}

impl From<proc_macro2::LexError> for ParseError {
	fn from(err: proc_macro2::LexError) -> Self {
		ParseError::LexError(err)
	}
}

impl std::str::FromStr for Item {
	type Err = ParseError;

	fn from_str(source: &str) -> Result<Self, Self::Err> {
		let stream = str::parse::<TokenStream>(source)?;
		parse_item(stream).map_err(ParseError::ParseError)
	}
}

pub fn parse_item(stream: TokenStream) -> Result<Item, ()> {
	let mut input = stream.into_iter().peekable();
	let attributes = parse_attributes(&mut input)?;
	let publicity = parse_publicity(&mut input);

	let first = input.peek();
	if let Some(TokenTree::Ident(ident)) = first {
		if ident == "enum" {
			parse_enum(&mut input, Some((attributes, publicity))).map(Item::Enum)
		} else if ident == "struct" {
			parse_struct(&mut input, Some((attributes, publicity))).map(Item::Struct)
		} else {
			Err(())
		}
	} else {
		Err(())
	}
}

impl std::str::FromStr for Enum {
	type Err = ParseError;

	fn from_str(source: &str) -> Result<Self, Self::Err> {
		let input = str::parse::<TokenStream>(source)?;
		let mut input = input.into_iter().peekable();
		parse_enum(&mut input, None).map_err(ParseError::ParseError)
	}
}

impl std::str::FromStr for Struct {
	type Err = ParseError;

	fn from_str(source: &str) -> Result<Self, Self::Err> {
		let input = str::parse::<TokenStream>(source)?;
		let mut input = input.into_iter().peekable();
		parse_struct(&mut input, None).map_err(ParseError::ParseError)
	}
}

fn parse_enum(input: &mut TokenIterator, parent: Option<ParentDecorators>) -> Result<Enum, ()> {
	let (attributes, publicity): ParentDecorators = if let Some(parent) = parent {
		let _ = input.next();
		parent
	} else {
		let attributes = parse_attributes(input)?;
		let publicity = parse_publicity(input);
		let _ = input.next(); // TODO assert is
		(attributes, publicity)
	};
	let name = parse_name(input)?;
	let mut variants: Vec<Variant> = Vec::new();
	if let Some(TokenTree::Group(group)) = input.next() {
		let item = group.stream();
		let mut input = item.into_iter().peekable();
		while input.peek().is_some() {
			let attributes = parse_attributes(&mut input)?;
			let name = parse_name(&mut input)?;
			let fields = parse_fields(&mut input)?;

			variants.push(Variant(Struct {
				publicity: Publicity::default(),
				name,
				fields,
				attributes,
			}));

			if let Some(tt) = input.peek() {
				if matches!(tt, TokenTree::Punct(punct) if punct.as_char() == ',') {
					let _ = input.next();
				} else {
					eprintln!("Expected comma in paren fields {tt:?}");
				}
			} else {
				break;
			}
		}
	}
	Ok(Enum { publicity, name, variants, attributes })
}

fn parse_struct(input: &mut TokenIterator, parent: Option<ParentDecorators>) -> Result<Struct, ()> {
	let (attributes, publicity): ParentDecorators = if let Some(parent) = parent {
		let _ = input.next();
		parent
	} else {
		let attributes = parse_attributes(input);
		let publicity = parse_publicity(input);
		let _ = input.next(); // TODO assert is
		(attributes?, publicity)
	};
	let name = parse_name(input);
	let fields = parse_fields(input);
	Ok(Struct { publicity, name: name?, fields: fields?, attributes })
}

// intentionally permissive here
fn parse_fields(input: &mut TokenIterator) -> Result<Fields, ()> {
	fn is_non_unit_fields(tt: &TokenTree) -> bool {
		if let TokenTree::Group(group) = tt {
			matches!(group.delimiter(), Delimiter::Parenthesis | Delimiter::Brace)
		} else {
			false
		}
	}

	if let Some(TokenTree::Group(group)) = input.next_if(is_non_unit_fields) {
		match group.delimiter() {
			Delimiter::Parenthesis => {
				let mut fields = Vec::new();
				let item = group.stream();
				let mut input = item.into_iter().peekable();
				while input.peek().is_some() {
					let attributes = parse_attributes(&mut input);
					let publicity = parse_publicity(&mut input);
					let r#type = parse_type(&mut input);
					fields.push(Field { attributes: attributes?, publicity, name: (), r#type });

					if let Some(tt) = input.peek() {
						if matches!(tt, TokenTree::Punct(punct) if punct.as_char() == ',') {
							let _ = input.next();
						} else {
							eprintln!("Expected comma in paren fields");
						}
					} else {
						break;
					}
				}
				Ok(Fields::Unnamed(fields))
			}
			Delimiter::Brace => {
				let mut fields = Vec::new();
				let item = group.stream();
				let mut input = item.into_iter().peekable();
				while input.peek().is_some() {
					let attributes = parse_attributes(&mut input)?;
					let publicity = parse_publicity(&mut input);
					let Some(name) = input.next() else {
						eprintln!("Expected name");
						break;
					};
					let name = if let TokenTree::Ident(ident) = name {
						ident.to_string()
					} else {
						eprintln!("no name");
						return Err(());
					};
					let next = input.next();
					if let Some(TokenTree::Punct(punct)) = next {
						if punct.as_char() != ':' {
							eprintln!("Expected colon");
							return Err(());
						}
					} else {
						eprintln!("Expected colon");
						return Err(());
					}

					let r#type = parse_type(&mut input);
					fields.push(Field { publicity, name, r#type, attributes });

					if let Some(tt) = input.peek() {
						if matches!(tt, TokenTree::Punct(punct) if punct.as_char() == ',') {
							let _ = input.next();
						} else {
							eprintln!("Expected comma in brace fields");
						}
					} else {
						break;
					}
				}
				Ok(Fields::Named(fields))
			}
			delimiter => {
				unreachable!("Unknown delimter {delimiter:?}");
				// Err(())
			}
		}
	} else {
		Ok(Fields::Unit)
	}
}

fn parse_publicity(input: &mut TokenIterator) -> Publicity {
	if let Some(token) = input.peek()
		&& let TokenTree::Ident(ident) = token
		&& ident == "pub"
	{
		let _ = input.next();

		if let Some(TokenTree::Group(group)) = input.peek() {
			let stream = group.stream();
			let _ = input.next();
			Publicity::Public(Some(stream))
		} else {
			Publicity::Public(None)
		}
	} else {
		Publicity::Private
	}
}

fn parse_name(input: &mut TokenIterator) -> Result<Name, ()> {
	let name = if let Some(TokenTree::Ident(ident)) = input.next() {
		ident.to_string()
	} else {
		return Err(());
	};
	if let Some(TokenTree::Punct(punct)) = input.peek()
		&& punct.as_char() == '<'
	{
		let _ = input.next();
		let mut generics = TokenStream::new();
		let mut height = 1;
		for token in input.by_ref() {
			if let TokenTree::Punct(ref punct) = token {
				match punct.as_char() {
					'>' => {
						height -= 1;
						if height == 0 {
							break;
						}
					}
					'<' => {
						height += 1;
					}
					_ => {}
				}
			}
			generics.extend(std::iter::once(token));
		}
		Ok(Name { name, generics: Some(Generics::Unprocessed(generics)) })
	} else {
		Ok(Name { name, generics: None })
	}
}

fn parse_type(input: &mut TokenIterator) -> Type {
	let mut height = 0_usize;
	let mut stream = TokenStream::new();
	while let Some(token) = input.peek() {
		if let TokenTree::Punct(punct) = token {
			match punct.as_char() {
				'>' => {
					height = height.saturating_sub(1);
				}
				'<' => {
					height += 1;
				}
				',' if height == 0 => {
					break;
				}
				_ => {}
			}
		}
		let token = input.next().unwrap();
		stream.extend(std::iter::once(token));
	}
	Type(stream)
}

fn parse_attributes(input: &mut TokenIterator) -> Result<Attributes, ()> {
	let mut attributes = Vec::new();
	while let Some(TokenTree::Punct(punct)) = input.peek()
		&& punct.as_char() == '#'
	{
		let _ = input.next();

		if let Some(TokenTree::Group(group)) = input.next()
			&& group.delimiter() == Delimiter::Bracket
		{
			let mut input = group.stream().into_iter().peekable();

			let path = {
				let next = input.next();
				let mut path = if let Some(TokenTree::Ident(ident)) = next {
					ident.to_string()
				} else {
					return Err(());
				};
				while let Some(TokenTree::Punct(punct)) = input.peek()
					&& punct.as_char() == ':'
				{
					// ::
					let _ = (input.next(), input.next());
					let next = input.next();
					if let Some(TokenTree::Ident(ident)) = next {
						use std::fmt::Write;

						let _ = write!(&mut path, "::{ident}");
					} else {
						return Err(());
					}
				}
				path
			};

			let value = if let Some(next) = input.next() {
				match next {
					TokenTree::Punct(punct) if punct.as_char() == '=' => {
						let rest: TokenStream = input.collect();
						AttributeValue::Equal(rest)
					}
					TokenTree::Group(group) => AttributeValue::Parenthesised(group.stream()),
					_tt => {
						return Err(());
					}
				}
			} else {
				AttributeValue::None
			};

			attributes.push(Attribute { path, value });
		} else {
			return Err(());
		}
	}
	Ok(attributes)
}
