use std::sync::{Arc, RwLock, RwLockReadGuard};
use crate::tokenizer::types::line::Line;
use crate::tokenizer::types::token::Token;
use crate::tokenizer::types::tokenType::TokenType;
use crate::tokenizer::tokenizer::readTokens;
// =================================================================================================

// todo desk
#[test]
fn bracketInLine() -> ()
{
  let buffer: Vec<u8> = b"(x + y)\n".to_vec();
  let result: Vec<Arc<RwLock<Line>>> = readTokens(&buffer, 0).0;

  //
  let lineGuard: RwLockReadGuard<Line> = result[0].read().unwrap();
  let tokens: &Vec<Token> = lineGuard.tokens.as_ref().expect("Токены линии.");

  //
  let tokenTypeStr: String = tokens[0].getDataType().to_string();
  assert_eq!(tokenTypeStr, TokenType::CircleBracketBegin.to_string(), "Ожидалась открывающая скобка.");

  //
  let innerLines: &Vec< Arc<RwLock<Line>> > = tokens[0].lines.as_ref().expect("Вложение скобок.");
  assert_eq!(innerLines.len(), 1);

  //
  let innerGuard: RwLockReadGuard<Line> = innerLines[0].read().unwrap();
  let innerTokens: &Vec<Token> = innerGuard.tokens.as_ref().expect("Токены внутри.");
  assert_eq!(innerTokens.len(), 3);

  //
  let firstToken: String = innerTokens[0].getData().toString().unwrap_or_default();
  assert_eq!(firstToken, "x");
}

// =================================================================================================

// todo desk
#[test]
fn nestedBracketsWithCommas() -> ()
{
  let buffer: Vec<u8> = b"((a), (b))\n".to_vec();
  let result: Vec<Arc<RwLock<Line>>> = readTokens(&buffer, 0).0;

  //
  let lineGuard: RwLockReadGuard<Line> = result[0].read().unwrap();
  let tokens: &Vec<Token> = lineGuard.tokens.as_ref().expect("Токены линии.");

  //
  assert_eq!(tokens[0].getDataType().to_string(), TokenType::CircleBracketBegin.to_string());

  //
  let innerLines: &Vec< Arc<RwLock<Line>> > = tokens[0].lines.as_ref().expect("Вложенные линии.");
  assert_eq!(innerLines.len(), 1, "Запятая не разделяет линии.");
}

// =================================================================================================
