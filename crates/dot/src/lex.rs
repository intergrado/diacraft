use super::{Error, MAX_TEXT};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Token {
    Id(String, bool),
    Html(String),
    Edge(bool),
    LBrace,
    RBrace,
    LBracket,
    RBracket,
    Equals,
    Colon,
    Semicolon,
    Comma,
    Plus,
    Eof,
}

impl Token {
    pub(crate) fn keyword(&self, word: &str) -> bool {
        matches!(self, Self::Id(name, false) if name.eq_ignore_ascii_case(word))
    }
}

pub(crate) struct Lexer<'a> {
    source: &'a str,
    offset: usize,
}

impl<'a> Lexer<'a> {
    pub(crate) fn new(source: &'a str) -> Self {
        Self { source, offset: 0 }
    }

    pub(crate) fn offset(&self) -> usize {
        self.offset
    }

    fn error(&self, reason: &'static str) -> Error {
        Error { offset: self.offset, reason }
    }

    fn remaining(&self) -> &'a str {
        self.source.get(self.offset..).unwrap_or_default()
    }

    fn advance(&mut self, bytes: usize) {
        self.offset = self.offset.saturating_add(bytes);
    }

    fn scan_until(&mut self, pattern: &str) -> bool {
        if let Some(at) = self.remaining().find(pattern) {
            self.advance(at + pattern.len());
            true
        } else {
            self.offset = self.source.len();
            false
        }
    }

    fn skip(&mut self) -> Result<(), Error> {
        loop {
            let rest = self.remaining();
            self.advance(rest.len() - rest.trim_start().len());
            let rest = self.remaining();
            if rest.starts_with("//") || rest.starts_with('#') {
                self.scan_until("\n");
            } else if rest.starts_with("/*") {
                self.advance(2);
                if !self.scan_until("*/") {
                    return Err(self.error("a block comment is not closed"));
                }
            } else {
                return Ok(());
            }
        }
    }

    pub(crate) fn next(&mut self) -> Result<Token, Error> {
        self.skip()?;
        let rest = self.remaining();
        if rest.starts_with("->") || rest.starts_with("--") {
            self.advance(2);
            return Ok(Token::Edge(rest.starts_with("->")));
        }
        let Some(first) = rest.chars().next() else { return Ok(Token::Eof) };
        let token = match first {
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            '=' => Token::Equals,
            ':' => Token::Colon,
            ';' => Token::Semicolon,
            ',' => Token::Comma,
            '+' => Token::Plus,
            '"' => return self.quoted(),
            '<' => return self.html(),
            c if letter(c) || c.is_ascii_digit() || matches!(c, '.' | '-') => return self.bare(),
            _ => return Err(self.error("unexpected character")),
        };
        self.advance(1);
        Ok(token)
    }

    fn bare(&mut self) -> Result<Token, Error> {
        let rest = self.remaining();
        let Some(first) = rest.chars().next() else { return Ok(Token::Eof) };
        let length = if letter(first) {
            rest.chars().take_while(|c| letter(*c) || c.is_ascii_digit()).map(char::len_utf8).sum()
        } else {
            let mut numbers = rest.as_bytes().iter().copied().peekable();
            let sign = usize::from(numbers.next_if_eq(&b'-').is_some());
            let mut leading = 0;
            while numbers.next_if(u8::is_ascii_digit).is_some() {
                leading += 1;
            }
            let dot = usize::from(numbers.next_if_eq(&b'.').is_some());
            let trailing = if dot != 0 { numbers.take_while(u8::is_ascii_digit).count() } else { 0 };
            if leading + trailing == 0 {
                return Err(self.error("a numeral needs a digit"));
            }
            sign + leading + dot + trailing
        };
        if length > MAX_TEXT {
            return Err(self.error("an identifier is too long"));
        }
        let name = rest.get(..length).ok_or_else(|| self.error("invalid identifier"))?.to_owned();
        self.advance(length);
        Ok(Token::Id(name, false))
    }

    fn quoted(&mut self) -> Result<Token, Error> {
        self.advance(1);
        let mut out = String::new();
        let mut chars = self.remaining().chars();
        while let Some(c) = chars.next() {
            self.advance(c.len_utf8());
            match c {
                '"' => return Ok(Token::Id(out, true)),
                '\\' => {
                    let Some(escaped) = chars.next() else { break };
                    self.advance(escaped.len_utf8());
                    match escaped {
                        '"' => out.push('"'),
                        '\n' => {}
                        '\r' if chars.as_str().starts_with('\n') => {
                            chars.next();
                            self.advance(1);
                        }
                        _ => {
                            out.push('\\');
                            out.push(escaped);
                        }
                    }
                }
                _ => out.push(c),
            }
            if out.len() > MAX_TEXT {
                return Err(self.error("a quoted string is too long"));
            }
        }
        Err(self.error("a quoted string is not closed"))
    }

    fn html(&mut self) -> Result<Token, Error> {
        self.advance(1);
        let start = self.offset;
        let base = self.remaining();
        let mut depth = 1_usize;
        let mut quote = None;
        let mut chars = base.char_indices();
        while let Some((index, c)) = chars.next() {
            if index > MAX_TEXT {
                return Err(self.error("an HTML-like label is too long"));
            }
            match c {
                c if quote == Some(c) => quote = None,
                _ if quote.is_some() => {}
                '"' | '\'' if depth > 1 => quote = Some(c),
                '<' if chars.as_str().starts_with("!--") => {
                    let rest = chars.as_str();
                    let end = rest.find("-->").ok_or_else(|| self.error("an HTML-like comment is not closed"))?;
                    let upto = index.saturating_add(end).saturating_add(4);
                    if upto > MAX_TEXT {
                        return Err(self.error("an HTML-like label is too long"));
                    }
                    while chars.clone().next().is_some_and(|(at, _)| at < upto) {
                        chars.next();
                    }
                }
                '<' => depth += 1,
                '>' => {
                    depth -= 1;
                    if depth == 0 {
                        let source = base.get(..index).ok_or_else(|| self.error("invalid HTML-like label"))?;
                        self.offset = start + index + 1;
                        return Ok(Token::Html(source.to_owned()));
                    }
                }
                _ => {}
            }
        }
        Err(self.error("an HTML-like label is not closed"))
    }
}

fn letter(c: char) -> bool {
    c == '_' || c.is_ascii_alphabetic() || !c.is_ascii()
}

pub(super) fn plain(source: &str) -> String {
    let mut result = String::new();
    let mut in_tag = false;
    let mut tag = String::new();
    let mut quote = None;
    let mut chars = source.chars();
    while let Some(c) = chars.next() {
        match c {
            c if quote == Some(c) => quote = None,
            _ if quote.is_some() => {}
            '"' | '\'' if in_tag => quote = Some(c),
            '<' if chars.as_str().starts_with("!--") => {
                let rest = chars.as_str();
                if let Some(after) = rest.find("-->").and_then(|end| rest.get(end + 3..)) {
                    chars = after.chars();
                }
            }
            '<' => {
                in_tag = true;
                tag.clear();
            }
            '>' if in_tag => {
                if tag.starts_with("br") || matches!(tag.as_str(), "/td" | "/tr") {
                    result.push(' ');
                }
                in_tag = false;
            }
            c if in_tag => {
                if tag.len() < 12 {
                    tag.push(c.to_ascii_lowercase());
                }
            }
            c => result.push(c),
        }
    }
    result.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&")
}
