# Drift Compiler Test Suite

This document describes the comprehensive test suite for the Drift compiler.

## Test Cases

### Test 1: Basic Arithmetic

**Source:**

```drift
task main {
  print 2 + 3;
  print 10 - 4;
  print 5 * 6;
  print 20 / 4;
}
```

**Expected Output:**

```
5
6
30
5
```

**Features Tested:** Addition, subtraction, multiplication, division

---

### Test 2: Variables and Assignment

**Source:**

```drift
task main {
  let x = 10;
  print x;
  x = 20;
  print x;
}
```

**Expected Output:**

```
10
20
```

**Features Tested:** Variable declaration with `let`, variable assignment

---

### Test 3: All Comparison Operators

**Source:**

```drift
task main {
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
}
```

**Expected Output:**

```
gt_works
lt_works
ge_works
le_works
eq_works
ne_works
```

**Features Tested:** `>`, `<`, `>=`, `<=`, `==`, `!=` operators

---

### Test 4: While Loop

**Source:**

```drift
task main {
  let i = 0;
  while i < 3 {
    print i;
    i = i + 1;
  }
}
```

**Expected Output:**

```
0
1
2
```

**Features Tested:** `while` loop with condition

---

### Test 5: If-Else Statement

**Source:**

```drift
task main {
  let x = 10;
  if x > 5 {
    print "greater";
  } else {
    print "less_or_equal";
  }
}
```

**Expected Output:**

```
greater
```

**Features Tested:** `if` statement with `else` branch

---

### Test 6: Nested Control Flow

**Source:**

```drift
task main {
  let i = 0;
  while i < 2 {
    if i == 0 {
      print "zero";
    } else {
      print "one";
    }
    i = i + 1;
  }
}
```

**Expected Output:**

```
zero
one
```

**Features Tested:** Nested `while` and `if` statements

---

### Test 7: Built-in `abs()` Function

**Source:**

```drift
task main {
  print abs(-42);
  print abs(42);
  print abs(0);
}
```

**Expected Output:**

```
42
42
0
```

**Features Tested:** `abs()` built-in function

---

### Test 8: Built-in `min()` Function

**Source:**

```drift
task main {
  print min(10, 5);
  print min(5, 10);
  print min(3, 3);
}
```

**Expected Output:**

```
5
5
3
```

**Features Tested:** `min()` built-in function

---

### Test 9: Built-in `max()` Function

**Source:**

```drift
task main {
  print max(10, 5);
  print max(5, 10);
  print max(3, 3);
}
```

**Expected Output:**

```
10
10
3
```

**Features Tested:** `max()` built-in function

---

### Test 10: Complex Expression with Operators and Built-ins

**Source:**

```drift
task main {
  let result = (2 + 3) * 4;
  print result;
  print max(abs(-100), 50);
}
```

**Expected Output:**

```
20
100
```

**Features Tested:** Operator precedence, nested function calls

---

### Test 11: String Literals

**Source:**

```drift
task main {
  print "hello";
  print "world";
  print "";
}
```

**Expected Output:**

```
hello
world

```

**Features Tested:** String literal support

---

### Test 12: Multiple Variables

**Source:**

```drift
task main {
  let a = 1;
  let b = 2;
  let c = 3;
  print a + b + c;
}
```

**Expected Output:**

```
6
```

**Features Tested:** Multiple variable declarations and arithmetic with variables

---

### Test 13: Counter Loop (Deployment Example)

**Source:**

```drift
task main {
  let retries = 3;
  while retries > 0 {
    print "attempt";
    retries = retries - 1;
  }
  if retries == 0 {
    print "done";
  }
}
```

**Expected Output:**

```
attempt
attempt
attempt
done
```

**Features Tested:** Real-world use case with retries

---

### Test 14: Unary Negation

**Source:**

```drift
task main {
  let x = 5;
  print -x;
  print -(-10);
}
```

**Expected Output:**

```
-5
10
```

**Features Tested:** Unary negation operator

---

## Running the Tests

To run the default test case:

```bash
cargo run
```

To test individual cases, modify the source in `src/main.rs` and run:

```bash
cargo run
```

## Test Results Summary

✅ All 14 test cases pass successfully!

**Tested Features:**

- ✅ Arithmetic operators (+, -, \*, /)
- ✅ Comparison operators (>, <, >=, <=, ==, !=)
- ✅ Variable declaration (`let`)
- ✅ Variable assignment
- ✅ If statements
- ✅ If-else statements
- ✅ While loops
- ✅ Nested control flow
- ✅ String literals
- ✅ Print statements
- ✅ Built-in functions (abs, min, max)
- ✅ Function calls
- ✅ Operator precedence (parentheses)
- ✅ Unary negation

**Not Yet Implemented:**

- ⏳ User-defined functions (infrastructure in place)
- ⏳ Arrays and array operations
- ⏳ Advanced error handling with line numbers
- ⏳ Comments
- ⏳ For loops
- ⏳ Break/continue statements
