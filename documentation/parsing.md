## Parsing

### Unit struct

```rust
struct X;
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Unit,
}
```

### Struct no fields

```rust
struct X();
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Unnamed(
		[],
	),
}
```

```rust
struct X { }
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Named(
		[],
	),
}
```

### Fields

```rust
struct X {
	a: String,
	b: usize
}
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Named(
		[
			Field {
				attributes: [],
				publicity: Private,
				name: "a",
				type: Type(
					TokenStream [
						Ident {
							sym: String,
						},
					],
				),
			},
			Field {
				attributes: [],
				publicity: Private,
				name: "b",
				type: Type(
					TokenStream [
						Ident {
							sym: usize,
						},
					],
				),
			},
		],
	),
}
```

### Attributes on fields

```rust
struct X {
	#[attr = x]
	a: String
}
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Named(
		[
			Field {
				attributes: [
					Attribute {
						path: "attr",
						value: Equal(
							TokenStream [
								Ident {
									sym: x,
								},
							],
						),
					},
				],
				publicity: Private,
				name: "a",
				type: Type(
					TokenStream [
						Ident {
							sym: String,
						},
					],
				),
			},
		],
	),
}
```

```rust
struct X(#[attr = x] String);
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Unnamed(
		[
			Field {
				attributes: [
					Attribute {
						path: "attr",
						value: Equal(
							TokenStream [
								Ident {
									sym: x,
								},
							],
						),
					},
				],
				publicity: Private,
				name: (),
				type: Type(
					TokenStream [
						Ident {
							sym: String,
						},
					],
				),
			},
		],
	),
}
```

```rust
struct X {
	#[attr = x]
	#[attr(67)]
	a: String
}
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Named(
		[
			Field {
				attributes: [
					Attribute {
						path: "attr",
						value: Equal(
							TokenStream [
								Ident {
									sym: x,
								},
							],
						),
					},
					Attribute {
						path: "attr",
						value: Parenthesised(
							TokenStream [
								Literal {
									lit: 67,
								},
							],
						),
					},
				],
				publicity: Private,
				name: "a",
				type: Type(
					TokenStream [
						Ident {
							sym: String,
						},
					],
				),
			},
		],
	),
}
```

### Attributes top level

```rust
#[derive(Debug)]
struct X {
	a: String
}
```

```
Struct {
	attributes: [
		Attribute {
			path: "derive",
			value: Parenthesised(
				TokenStream [
					Ident {
						sym: Debug,
					},
				],
			),
		},
	],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Named(
		[
			Field {
				attributes: [],
				publicity: Private,
				name: "a",
				type: Type(
					TokenStream [
						Ident {
							sym: String,
						},
					],
				),
			},
		],
	),
}
```

### Generics in name

```rust
struct Wrapper<T>(T);
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "Wrapper",
		generics: Some(
			Unprocessed(
				TokenStream [
					Ident {
						sym: T,
					},
				],
			),
		),
	},
	fields: Unnamed(
		[
			Field {
				attributes: [],
				publicity: Private,
				name: (),
				type: Type(
					TokenStream [
						Ident {
							sym: T,
						},
					],
				),
			},
		],
	),
}
```

### Generics in field

```rust
struct Wrapper<T>(Vec<T>);
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "Wrapper",
		generics: Some(
			Unprocessed(
				TokenStream [
					Ident {
						sym: T,
					},
				],
			),
		),
	},
	fields: Unnamed(
		[
			Field {
				attributes: [],
				publicity: Private,
				name: (),
				type: Type(
					TokenStream [
						Ident {
							sym: Vec,
						},
						Punct {
							char: '<',
							spacing: Alone,
						},
						Ident {
							sym: T,
						},
						Punct {
							char: '>',
							spacing: Alone,
						},
					],
				),
			},
		],
	),
}
```

### Publicity of item

```rust
pub struct X;
```

```
Struct {
	attributes: [],
	publicity: Public(
		None,
	),
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Unit,
}
```

```rust
pub(property) struct X;
```

```
Struct {
	attributes: [],
	publicity: Public(
		Some(
			TokenStream [
				Ident {
					sym: property,
				},
			],
		),
	),
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Unit,
}
```

### Publicity of field

```rust
struct X {
	pub x: String
}
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Named(
		[
			Field {
				attributes: [],
				publicity: Public(
					None,
				),
				name: "x",
				type: Type(
					TokenStream [
						Ident {
							sym: String,
						},
					],
				),
			},
		],
	),
}
```

```rust
struct X(pub String);
```

```
Struct {
	attributes: [],
	publicity: Private,
	name: Name {
		name: "X",
		generics: None,
	},
	fields: Unnamed(
		[
			Field {
				attributes: [],
				publicity: Public(
					None,
				),
				name: (),
				type: Type(
					TokenStream [
						Ident {
							sym: String,
						},
					],
				),
			},
		],
	),
}
```
