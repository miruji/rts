use crate::tokenizer::tokenizer::readTokensSimple;
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use std::sync::{Arc, RwLock, RwLockReadGuard};
// =================================================================================================

/// Токен тега: `SquareBracketBegin` с одной вложенной линией `[Word("ffi")]` —
/// ровно то, что читает `tags.rs::isFfiTagToken`. todo rewrite desc
#[test]
fn tagToken() -> ()
{
  let mut buffer: Vec<u8> = b"[ffi] test() { lib.hello(4) }\n".to_vec();
  let lines: Vec< Arc<RwLock<Line>> > = readTokensSimple(&mut buffer);
  assert_eq!(lines.len(), 1);

  let lineGuard: RwLockReadGuard<Line> = lines[0].read().unwrap();
  let tokens: &Vec<Token> = lineGuard.tokens.as_ref().expect("Токены линии");
  assert_eq!(tokens.len(), 3, "тег, имя, параметры");

  // Тег: одна вложенная линия с одним словом `ffi`.
  assert_eq!(tokens[0].getDataType().to_string(), TokenType::SquareBracketBegin.to_string());
  let tagLines: &Vec< Arc<RwLock<Line>> > = tokens[0].lines.as_ref().expect("Вложение тега");
  assert_eq!(tagLines.len(), 1);
  let tagGuard: RwLockReadGuard<Line> = tagLines[0].read().unwrap();
  let tagTokens: &Vec<Token> = tagGuard.tokens.as_ref().expect("Токены тега");
  assert_eq!(tagTokens.len(), 1);
  assert_eq!(tagTokens[0].getDataType().to_string(), TokenType::Word.to_string());
  assert_eq!(tagTokens[0].getData().toString().unwrap_or_default(), "ffi");
}

// =================================================================================================

/// `[ffi] name() { ... }` в одну линию.
#[test]
fn methodOneLine() -> ()
{
  let mut buffer: Vec<u8> = b"[ffi] test() { lib.hello(4) }\n".to_vec();
  let lines: Vec< Arc<RwLock<Line>> > = readTokensSimple(&mut buffer);
  assert_eq!(lines.len(), 1);

  let lineGuard: RwLockReadGuard<Line> = lines[0].read().unwrap();
  let tokens: &Vec<Token> = lineGuard.tokens.as_ref().expect("Токены линии");
  assert_eq!(tokens.len(), 3);

  // Имя и пустые параметры.
  assert_eq!(tokens[1].getDataType().to_string(), TokenType::Word.to_string());
  assert_eq!(tokens[1].getData().toString().unwrap_or_default(), "test");
  assert_eq!(tokens[2].getDataType().to_string(), TokenType::CircleBracketBegin.to_string());
  assert_eq!(tokens[2].lines.as_ref().map(|l| l.len()), Some(0), "Параметров нет");

  // Тело - вложение линии, не токен.
  let inner: &Vec< Arc<RwLock<Line>> > = lineGuard.lines.as_ref().expect("Тело структуры");
  assert_eq!(inner.len(), 1);
  let innerGuard: RwLockReadGuard<Line> = inner[0].read().unwrap();
  let innerTokens: &Vec<Token> = innerGuard.tokens.as_ref().expect("Токены тела");
  assert_eq!(innerTokens.len(), 2, "Ссылка и вызов");
  assert_eq!(innerTokens[0].getDataType().to_string(), TokenType::Link.to_string());
}

// =================================================================================================

/// `[ffi] name() {...` и переносы линий.
#[test]
fn methodMultiline() -> ()
{
  let mut buffer: Vec<u8> =
    b"[ffi] test() {\n  lib: Pointer = importNative(\"./x.so\")\n  lib.hello(4)\n}\n".to_vec();
  let lines: Vec< Arc<RwLock<Line>> > = readTokensSimple(&mut buffer);
  assert_eq!(lines.len(), 1, "Тег и тело - одна линия");

  let lineGuard: RwLockReadGuard<Line> = lines[0].read().unwrap();
  let tokens: &Vec<Token> = lineGuard.tokens.as_ref().expect("Токены линии");
  assert_eq!(tokens.len(), 3, "тег, имя, параметры");

  let inner: &Vec< Arc<RwLock<Line>> > = lineGuard.lines.as_ref().expect("Тело структуры");
  assert_eq!(inner.len(), 2, "Две линии тела");
}

// =================================================================================================
