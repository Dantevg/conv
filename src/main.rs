use std::env::args;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum Format {
	Binary,
	Decimal,
	Hexadecimal,
	Unicode,
}

impl Format {
	pub fn format(self, value: u64) -> String {
		match self {
			Format::Binary => format!("0b{:b}", value),
			Format::Decimal => format!("{}", value),
			Format::Hexadecimal => format!("0x{:x}", value),
			Format::Unicode => format!("{}", char::from_u32(value as u32).unwrap_or(' ')),
		}
	}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Value(Format, u64);

impl Value {
	pub fn display(self) {
		match self.0 {
			Format::Binary => println!("as binary {}", self.0.format(self.1)),
			Format::Decimal => println!("as decimal {}", self.0.format(self.1)),
			Format::Hexadecimal => println!("as hexadecimal {}", self.0.format(self.1)),
			Format::Unicode => println!("as unicode '{}'", self.0.format(self.1)),
		}
		println!("  binary  {}", Format::Binary.format(self.1));
		println!("  decimal {}", Format::Decimal.format(self.1));
		println!("  hex     {}", Format::Hexadecimal.format(self.1));
		println!("  unicode '{}'", Format::Unicode.format(self.1));
		println!();
	}
}

fn main() {
	let args: Vec<String> = args().collect();
	args.iter().filter_map(parse).for_each(Value::display);
}

fn parse(input: &String) -> Option<Value> {
	if input.starts_with("0b") {
		Some(Value(
			Format::Binary,
			u64::from_str_radix(&input[2..], 2).ok()?,
		))
	} else if input.starts_with("0x") {
		Some(Value(
			Format::Hexadecimal,
			u64::from_str_radix(&input[2..], 16).ok()?,
		))
	} else if let Ok(num) = input.parse::<u64>() {
		Some(Value(Format::Decimal, num))
	} else if input.chars().count() == 1 {
		Some(Value(Format::Unicode, input.chars().next()? as u64))
	} else {
		None
	}
}
