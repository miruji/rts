use std::sync::{Arc, RwLock, RwLockReadGuard};
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::tokenizer::readTokens;
// =================================================================================================

// todo desk
#[test]
fn emptyBuffer() -> ()
{
  let buffer: Vec<u8> = vec![];
  let result: Vec<Arc<RwLock<Line>>> = readTokens(&buffer, 0).0;

  //
  assert_eq!(result.len(), 0, "Пустой буфер не даёт линий.");
}

// =================================================================================================

// todo desk
#[test]
fn autoNewline() -> ()
{
  let buffer: Vec<u8> = b"a".to_vec();
  let result: Vec<Arc<RwLock<Line>>> = readTokens(&buffer, 0).0;

  //
  assert_eq!(result.len(), 1, "Автодобавление \\n не ломает структуру.");

  //
  let guard: RwLockReadGuard<Line> = result[0].read().unwrap();
  let tokens: &Vec<Token> = guard.tokens.as_ref().expect("Ожидается токен.");
  assert_eq!(tokens.len(), 1);
}

// =================================================================================================
