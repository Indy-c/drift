// Test suite for Drift compiler
// This file contains various test programs that demonstrate Drift features

pub struct TestCase {
    pub name: &'static str,
    pub source: &'static str,
    pub expected_output: Vec<&'static str>,
}

pub fn get_test_cases() -> Vec<TestCase> {
    vec![
        // Test 1: Basic arithmetic
        TestCase {
            name: "basic_arithmetic",
            source: r#"task main {
  print 2 + 3;
  print 10 - 4;
  print 5 * 6;
  print 20 / 4;
}"#,
            expected_output: vec!["5", "6", "30", "5"],
        },
        
        // Test 2: Variables and assignment
        TestCase {
            name: "variables_and_assignment",
            source: r#"task main {
  let x = 10;
  print x;
  x = 20;
  print x;
}"#,
            expected_output: vec!["10", "20"],
        },
        
        // Test 3: All comparison operators
        TestCase {
            name: "comparison_operators",
            source: r#"task main {
  if 5 > 3 {
    print "gt_works";
  }
  if 3 < 5 {
    print "lt_works";
  }
  if 5 >= 5 {
    print "ge_works";
  }
  if 5 <= 5 {
    print "le_works";
  }
  if 5 == 5 {
    print "eq_works";
  }
  if 5 != 3 {
    print "ne_works";
  }
}"#,
            expected_output: vec!["gt_works", "lt_works", "ge_works", "le_works", "eq_works", "ne_works"],
        },
        
        // Test 4: While loop
        TestCase {
            name: "while_loop",
            source: r#"task main {
  let i = 0;
  while i < 3 {
    print i;
    i = i + 1;
  }
}"#,
            expected_output: vec!["0", "1", "2"],
        },
        
        // Test 5: If-else
        TestCase {
            name: "if_else",
            source: r#"task main {
  let x = 10;
  if x > 5 {
    print "greater";
  } else {
    print "less_or_equal";
  }
}"#,
            expected_output: vec!["greater"],
        },
        
        // Test 6: Nested control flow
        TestCase {
            name: "nested_control_flow",
            source: r#"task main {
  let i = 0;
  while i < 2 {
    if i == 0 {
      print "zero";
    } else {
      print "one";
    }
    i = i + 1;
  }
}"#,
            expected_output: vec!["zero", "one"],
        },
        
        // Test 7: Built-in abs function
        TestCase {
            name: "builtin_abs",
            source: r#"task main {
  print abs(-42);
  print abs(42);
  print abs(0);
}"#,
            expected_output: vec!["42", "42", "0"],
        },
        
        // Test 8: Built-in min function
        TestCase {
            name: "builtin_min",
            source: r#"task main {
  print min(10, 5);
  print min(5, 10);
  print min(3, 3);
}"#,
            expected_output: vec!["5", "5", "3"],
        },
        
        // Test 9: Built-in max function
        TestCase {
            name: "builtin_max",
            source: r#"task main {
  print max(10, 5);
  print max(5, 10);
  print max(3, 3);
}"#,
            expected_output: vec!["10", "10", "3"],
        },
        
        // Test 10: Complex expression
        TestCase {
            name: "complex_expression",
            source: r#"task main {
  let result = (2 + 3) * 4;
  print result;
  print max(abs(-100), 50);
}"#,
            expected_output: vec!["20", "100"],
        },
        
        // Test 11: String literals
        TestCase {
            name: "string_literals",
            source: r#"task main {
  print "hello";
  print "world";
  print "";
}"#,
            expected_output: vec!["hello", "world", ""],
        },
        
        // Test 12: Multiple variables
        TestCase {
            name: "multiple_variables",
            source: r#"task main {
  let a = 1;
  let b = 2;
  let c = 3;
  print a + b + c;
}"#,
            expected_output: vec!["6"],
        },
        
        // Test 13: Counter loop (retries example)
        TestCase {
            name: "counter_loop",
            source: r#"task main {
  let retries = 3;
  while retries > 0 {
    print "attempt";
    retries = retries - 1;
  }
  if retries == 0 {
    print "done";
  }
}"#,
            expected_output: vec!["attempt", "attempt", "attempt", "done"],
        },
        
        // Test 14: Unary negation
        TestCase {
            name: "unary_negation",
            source: r#"task main {
  let x = 5;
  print -x;
  print -(-10);
}"#,
            expected_output: vec!["-5", "10"],
        },
    ]
}
