use std::fmt::{Display, Formatter};
use std::fs::File;
use std::io::{self, Read, Write};
use lang_c::{ast::*, loc};
use lang_c::ast::FunctionDefinition;
use lang_c::driver::{self, Config, Parse};
use lang_c::print::Printer;
use lang_c::span::{Node, Span};
use lang_c::visit::{self, visit_derived_declarator, visit_do_while_statement, visit_for_statement, visit_if_statement, visit_unary_operator_expression, visit_while_statement, Visit};
use std::collections::HashMap;
use core::hash::Hash;
// Run by: cargo run -- test.c

//TODODone Create an AST analyzer for C source code by implementing the TODOs
//Your final result should:
//  - have no compiler errors or warnings
//  - not clone any AST nodes because a node owns it children
//    Cloning a node, therefore, clones the whole subtree underneath it
//  - deal with errors in the main function (i.e., errors in functions should be propagated to, and handled in main)

//Rust concepts you will touch on:
//  cargo, command line arguments, pattern matching, compound types, error handling, ownership, mutablity, borrowing, move semantics
//  file operations, string operations, container objects, slices, iterators
//  external crates, lifetimes, documentation
//Look at the syntax cheat sheet!

fn group_by_function_name<T: Eq + Hash>(data: &Vec<(T, Span)>) -> HashMap<&T, Vec<Span>> {
  let mut grouped_data = HashMap::new();

  for (function_name, span) in data.iter() {
    grouped_data.entry(function_name)
        .or_insert(vec![])
        .push(*span);
  }

  grouped_data
}

#[derive(PartialEq, Eq, Hash)]
enum DecisionPoint {
  If,
  While,
  DoWhile,
  For
}

impl Display for DecisionPoint {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    match self {
      DecisionPoint::If => write!(f, "if"),
      DecisionPoint::While => write!(f, "while"),
      DecisionPoint::DoWhile => write!(f, "do while"),
      DecisionPoint::For => write!(f, "for"),
    }
  }
}

struct Statistics {
  src: String,
  pointer_dereferences_count: u32, //Occurances of the * operator, check the DerivedDeclarator Pointer
  pointer_creations_count: u32, //Occurances of the & operator, Unary Operator Address
  decision_points: Vec<(DecisionPoint, Span)>
}

impl<'ast> Visit<'ast> for Statistics {
  // For the &
  // https://docs.rs/lang-c/latest/lang_c/visit/fn.visit_unary_operator_expression.html
  fn visit_unary_operator_expression(&mut self, unary_operator_expression: &'ast UnaryOperatorExpression, span: &'ast Span) {
    if UnaryOperator::Address == unary_operator_expression.operator.node {
      self.pointer_creations_count += 1;
    }

    visit_unary_operator_expression(self, unary_operator_expression, span);
  }

  // For the *
  // https://docs.rs/lang-c/latest/lang_c/visit/fn.visit_derived_declarator.html
  fn visit_derived_declarator(&mut self, derived_declarator: &'ast DerivedDeclarator, span: &'ast Span) {
    if let DerivedDeclarator::Pointer(_) = derived_declarator {
      self.pointer_dereferences_count += 1;
    }

    visit_derived_declarator(self, derived_declarator, span);
  }

  // For the statements
  fn visit_if_statement(&mut self, if_statement: &'ast IfStatement, span: &'ast Span) {
    self.decision_points.push((DecisionPoint::If, span.clone()));
    visit_if_statement(self, if_statement, span);
  }

  fn visit_while_statement(&mut self, while_statement: &'ast WhileStatement, span: &'ast Span) {
    self.decision_points.push((DecisionPoint::While, span.clone()));
    visit_while_statement(self, while_statement, span);
  }

  fn visit_do_while_statement(&mut self, do_while_statement: &'ast DoWhileStatement, span: &'ast Span) {
    self.decision_points.push((DecisionPoint::DoWhile, span.clone()));
    visit_do_while_statement(self, do_while_statement, span);
  }

  fn visit_for_statement(&mut self, for_statement: &'ast ForStatement, span: &'ast Span) {
    self.decision_points.push((DecisionPoint::For, span.clone()));
    visit_for_statement(self, for_statement, span);
  }
}

impl Display for Statistics {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {


    // Print the functions if enzo
    let groups = group_by_function_name(&self.decision_points);

    for entry in groups {
      let function_name = entry.0;
      let spans = entry.1;

      writeln!(f, " - {}", function_name)?;

      for span in spans {
        let (pretty, _) = format_span(&self.src, &span);
        writeln!(f, "   - {}", pretty)?;
      }
    }
    //  - function_1 (if, while, do-while en for):
    //    - <filename_1_0>:<start_function>-<end_line_1_0>
    Ok(())
  }
}

impl Statistics {
  fn new(src: String) -> Statistics {
    Statistics { src, pointer_dereferences_count: 0, pointer_creations_count: 0, decision_points: Vec::new() }
  }

  fn run(&mut self, node: &Node<ExternalDeclaration>) {
    self.visit_external_declaration(&node.node, &node.span);
  }
}

// https://docs.rs/lang-c/latest/lang_c/visit/index.html
// https://docs.rs/lang-c/latest/lang_c/visit/fn.visit_function_definition.html
struct FunctionNames {
  function_names: Vec<String>
}

impl<'ast> Visit<'ast> for FunctionNames {
  fn visit_function_definition(
    &mut self,
    f: &'ast FunctionDefinition,
    _span: &'ast Span)
  {
    if let DeclaratorKind::Identifier(identifier) = &f.declarator.node.kind.node {
      self.function_names.push(identifier.node.name.clone())
    }
  }
}

struct SecurityChecker {
  src: String,
  unsafe_function_call: Vec<(String, Span)>,
  undefined_variables: Vec<(String, Span)>
}

impl<'ast> Visit<'ast> for SecurityChecker {
  // https://docs.rs/lang-c/latest/lang_c/visit/fn.visit_call_expression.html
  fn visit_call_expression(&mut self, call_expr: &'ast CallExpression, _span: &'ast Span) {

    if let Expression::Identifier(identifier) = &call_expr.callee.node {
      if UNSAFE_FUNCTIONS.contains(&identifier.node.name.as_str()) {
        self.unsafe_function_call.push((identifier.node.name.clone(), _span.clone()));
      }
    }

    visit::visit_call_expression(self, call_expr, _span);
  }

  //https://docs.rs/lang-c/latest/lang_c/visit/fn.visit_declaration.html
  fn visit_declaration(&mut self, declaration: &'ast Declaration, _span: &'ast Span) {
    for declarator in &declaration.declarators {
      if declarator.node.initializer.is_none() {
        if let DeclaratorKind::Identifier(identifier) = &declarator.node.declarator.node.kind.node {
          self.undefined_variables.push((identifier.node.name.clone(), _span.clone()));
        }
      }
    }

    visit::visit_declaration(self, declaration, _span);
  }
}

impl SecurityChecker {
  pub fn new(src: String) -> SecurityChecker {
    SecurityChecker { unsafe_function_call: Vec::new(), undefined_variables: Vec::new(), src}
  }

  pub fn run(&mut self, node: &Node<ExternalDeclaration>) {
    // Find unsafe function calls
    // List through all function calls and check if in the list of UNSAFE, iterate through
    // ExternalDeclaration -> FunctionDefinition -> Statement -> Compound -> BlockItem -> {Declaration, Statement}
    // List through declaration and statement to find Expression -> CallExpression

    // Find uninitialized variables
    // Go through the tree, find all declarations, create list of struct that maintains a declration and a boolean INITIALIZED, wether or not the declaration is initialized

    self.visit_external_declaration(&node.node, &node.span);

  }
}

// https://doc.rust-lang.org/std/fmt/trait.Display.html#tymethod.fmt
impl Display for SecurityChecker {
  fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
    writeln!(f,"Uninitialized Variables:")?;

    //  - Variable '<var_name_1>' at <filename_1>:<start_line_1>-<end_line_1>: <code_line_snippet_1>

    for declaration in &self.undefined_variables {
      let (pretty, snippet) = format_span(&self.src, &declaration.1);
      writeln!(f, " - Variable '{}' at {}: {}", &declaration.0, &pretty, &snippet)?;
    }

    writeln!(f,"Unsafe Function Calls:")?;

    // Group by function name

    //  - function_1:
    //    - <filename_1_0>:<start_line_1_0>-<end_line_1_0>
    //    - <filename_1_1>:<start_line_1_1>-<end_line_1_1>
    //  - function_2:
    //    - <filename_2_0>:<start_line_2_0>-<end_line_2_0>

    let groups = group_by_function_name(&self.unsafe_function_call);

    for entry in groups {
      let function_name = entry.0;
      let spans = entry.1;

      writeln!(f, " - {}", function_name)?;

      for span in spans {
        let (pretty, _) = format_span(&self.src, &span);
        writeln!(f, "   - {}", &pretty)?;
      }
    }

    Ok(())
  }
}

//TODODone
fn find_main_function(translation_unit: &TranslationUnit) -> Option<&Node<ExternalDeclaration>> {
    for element in translation_unit.0.iter() {
      //if matches!(element.node, ExternalDeclaration::FunctionDefinition(_)) {
      if let ExternalDeclaration::FunctionDefinition(function_definition) = &element.node {
        if let DeclaratorKind::Identifier(identifier) = &function_definition.node.declarator.node.kind.node {
          if identifier.node.name == "main"{
            return Some(&element);
          }
        }
      }
    }

  None
}

//TODODone
fn report<D: Display, W: Write>(display: D, write: &mut W) {
  //TODODone Prefix the log with a timestamp
  writeln!(write, "## LOG: {} ##", chrono::offset::Local::now()).unwrap();
  writeln!(write, "{}", display).unwrap();
}

//TODODone Format a source code locations represented by arg:span
//Return a tuple with:
//  1. a pretty string representation of the source location (for example: <file_name>:<start_line>-<end_line>)
//  2. a string slice to the associated region in arg:src
//A Span's start and end field are indices in the source string returned by driver::parse
//Use loc::get_location_for_offset function to get proper line numbers from the offsets (don't bother for nested includes)
fn format_span<'l>(src: &'l str, span: &Span) -> (String, &'l str) {
  // <filename_1>:<start_line_1>-<end_line_1>

  let start = loc::get_location_for_offset(&src, span.start);
  let end = loc::get_location_for_offset(&src, span.end);

  let mut pretty = String::new();
  pretty.push_str(start.0.file);
  pretty.push_str(":");
  pretty.push_str(start.0.line.to_string().trim_end());
  pretty.push_str("-");
  pretty.push_str(end.0.line.to_string().trim_end());

  let snippet = &src[span.start..span.end];
  (pretty, snippet)
}

//Imagine this list could be very long
//Use a data structure from the standard library to efficiently check membership
const UNSAFE_FUNCTIONS: [&str; 3] = ["gets", "sprintf", "atoi"];

fn main() -> Result<(), Box<dyn std::error::Error>> {
  //0. Parse the command line arguments
  let filename = std::env::args().nth(1).expect("No filename given!");
  println!("filename: {}", filename);

  //1. STRING OPERATIONS
  //TODODone Open the source file, replace all tab indentations with space indentations, write result to a new file
  //Beware of UTF8 (each character can be multiple bytes long)
  let mut file = File::open(&filename)?;
  let mut contents = String::new();
  file.read_to_string(&mut contents)?;

  contents = contents.replace("\t", " ");

  let mut new_filename = "new_".to_string();
  new_filename.push_str(&filename);
  let mut new_file = File::create(new_filename)?;
  write!(new_file, "{}", contents)?;

  //2. AST OPERATIONS
  let config = Config::with_gcc(); //use with_clang() for clang
  let Parse {source: src, unit: translation_unit} = driver::parse(&config, &filename)?;
  //`src` is the string representation of the source AFTER the preprocessor ran
  //`translation_unit` is the top node of the AST

  //Pretty print the AST
  //Printer implements the Visit trait
  let mut formatted_ast = String::new();
  //Printer implements the Visit trait
  let mut printer = Printer::new(&mut formatted_ast);
  printer.visit_translation_unit(&translation_unit);
  //Use this to get an overview and structure of the AST
  println!("{}", formatted_ast);

  //2.1 Look for the main function, if any (use an Option)
  //Do not use the Visit trait
  let main = find_main_function(&translation_unit).unwrap();

  //2.2 Collect and print out the names of all defined functions
  //TODODone Implement the Visit trait on a new struct type
  //The struct type should have a member field to store the function names
  let mut visitor = FunctionNames {
    function_names: Vec::new(),
  };

  // https://docs.rs/lang-c/latest/lang_c/visit/fn.visit_translation_unit.html
  visitor.visit_translation_unit(&translation_unit);
  println!("Defined functions in {}:", &filename);
  for name in &visitor.function_names {
    println!("- {}", name);
  }

  //2.3 Find (named) uninitialized variables and unsafe or discouraged function calls in the main function you found earlier (using the Visit trait)
  let mut security_checker = SecurityChecker::new(src.to_owned());
  //TODODone Run analysis
  security_checker.run(&main);
  //Implement the Display trait to pretty print the results: the locations of uninitialized variables, and calls to unsafe functions (see global UNSAFE_FUNCTIONS) grouped by function name
  //Use the format_span function to format Span instances
  //For example:
  //Uninitialized Variables:
  //  - Variable '<var_name_1>' at <filename_1>:<start_line_1>-<end_line_1>: <code_line_snippet_1>
  //  - Variable '<var_name_2>' at <filename_2>:<start_line_2>-<end_line_2>: <code_line_snippet_2>
  //Unsafe Function Calls:
  //  - function_1:
  //    - <filename_1_0>:<start_line_1_0>-<end_line_1_0>
  //    - <filename_1_1>:<start_line_1_1>-<end_line_1_1>
  //  - function_2:
  //    - <filename_2_0>:<start_line_2_0>-<end_line_2_0>
  println!("Security Issues: \n{}", security_checker);

  //2.4 Gather statistics on the translation unit
  let mut stats = Statistics::new(src.to_owned());
  //TODODone Run analysis
  stats.run(&main);
  println!("Gathered statistics: \n{}", stats);
  //2.5 TODODone Extend Statistics to collect all decision points in the program (create a polymorphic type to represent all if, while, do while, and for statements)
  //TODODone Display should pretty print the locations of the decisions points

  //2.6 Report everything that implements the Display trait to anything that implements std::io::Write
  let mut output_file = File::create("report.txt")?;
  report(security_checker, &mut output_file);
  report(stats, &mut io::stdout());

  Ok(())
}
