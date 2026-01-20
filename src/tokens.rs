#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Token {
    Inc,
    Dec,
    Add,
    Sub,
    Output,
    Accept,
    JumpIfZero,
    JumpIfNonZero,
    Comment(char),
}

pub trait Tokenizable: Sized {
    fn tokenize(self) -> Tokenizer<Self>;
}

impl<I> Tokenizable for I
where
    I: Iterator<Item = char> + Sized,
{
    fn tokenize(self) -> Tokenizer<Self> {
        Tokenizer::new(self)
    }
}

pub struct Tokenizer<I> {
    iter: I,
}

impl<I> Tokenizer<I> {
    pub fn new(iter: I) -> Self {
        Self { iter }
    }
}

impl<I> Iterator for Tokenizer<I>
where
    I: Iterator<Item = char>,
{
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        self.iter.next().map(|ch| match ch {
            '>' => Token::Inc,
            '<' => Token::Dec,
            '+' => Token::Add,
            '-' => Token::Sub,
            '.' => Token::Output,
            ',' => Token::Accept,
            '[' => Token::JumpIfZero,
            ']' => Token::JumpIfNonZero,
            _ => Token::Comment(ch),
        })
    }
}
