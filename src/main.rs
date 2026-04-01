use {
	logos::Logos,
	std::io::{BufRead, Result, stdin},
};
#[derive(Logos, Debug, PartialEq)]
pub enum Token {
	#[token("=")]
	Equals,
	#[token("+")]
	Plus,
	#[token("-")]
	Minus,
	#[token("*")]
	Star,
	#[token("/")]
	Slash,
	#[token("(")]
	LParen,
	#[token(")")]
	RParen,
	#[token("{")]
	LBrace,
	#[token("}")]
	RBrace,
	#[token(";")]
	Semi,
	#[token("[")]
	LBracket,
	#[token("]")]
	RBracket,
	#[token(",")]
	Comma,
	#[token("!")]
	Bang,
	#[token("<")]
	Lt,
	#[token(">")]
	Gt,
	#[token("+=")]
	PlusEquals,
	#[token("++")]
	Concat,
	#[token("&&")]
	And,
	#[token("||")]
	Or,
	#[token("..")]
	Ellipsis,
	#[token("<=")]
	LtEq,
	#[token(">=")]
	GtEq,
	#[token("==")]
	EqEq,
	#[token("!=")]
	BangEq,
	#[token("fn")]
	Fn,
	#[token("if")]
	If,
	#[token("let")]
	Let,
	#[token("for")]
	For,
	#[token("else")]
	Else,
	#[token("while")]
	While,
	#[token("loop")]
	Loop,
	#[token("return")]
	Return,
	#[regex("(?i)[a-z_][a-z_0-9]*", |lex|lex.slice().to_owned())]
	Ident(String),
	#[regex(r#""([^"\\\x00-\x1F]|\\(["\\bnfrt/]|u(?i:[a-f0-9]{4})))*""#, |lex| {
		let s = lex.slice();
		let (start, end) = (
			s.char_indices().nth(1).unwrap().0,
			s.char_indices().rev().nth(1).unwrap().0
		);
		s[start..=end].to_owned()
	})]
	String(String),
	#[regex("[0-9]+", |lex|lex.slice().parse::<u64>().unwrap())]
	Number(u64),
}
fn tokenise(lines: String) -> Result<Vec<Token>> {
	let lexer = Token::lexer(lines.as_str());
	let mut tokens = vec![];
	for t in lexer {
		if let Ok(token) = t {
			tokens.push(token)
		}
	}
	Ok(tokens)
}
fn main() -> Result<()> {
	let mut lines = String::new();
	for line_result in stdin().lock().lines() {
		lines += format!("{}\n", line_result?).as_str()
	}
	let tokens = tokenise(lines)?;
	for token in &tokens {
		println!("{token:?}");
	}
	Ok(())
}
