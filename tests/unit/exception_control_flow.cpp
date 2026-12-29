#include <stdio.h>

struct Tracer {
  int id;
  Tracer(int id) : id(id) {}
  ~Tracer() { printf("~%d\n", id); }
};

int leave_loop(int stop) {
  int sum = 0;
  for (int i = 0; i < 6; ++i) {
    Tracer tracer(i);
    try {
      if (i == 1) {
        continue;
      }
      if (i == stop) {
        break;
      }
      if (i == 4) {
        return sum;
      }
      if (i == 2) {
        throw i;
      }
      sum += i;
    } catch (int e) {
      sum += 10 * e;
      if (stop == 2 * e + 1) {
        break;
      }
      continue;
    }
    sum += 100;
  }
  return -sum;
}

int leave_while() {
  int n = 0;
  while (true) {
    try {
      do {
        ++n;
        if (n == 3) {
          throw n;
        }
      } while (n % 2 != 0);
      if (n > 5) {
        break;
      }
    } catch (int) {
      printf("caught at %d\n", n);
    }
  }
  return n;
}

int leave_switch(int x) {
  switch (x) {
  case 0:
    try {
      throw x;
    } catch (int) {
      break;
    }
  case 1:
    try {
      printf("one\n");
    } catch (int) {
      break;
    }
  case 2:
    return 2;
  default:
    try {
      switch (x) {
      case 3:
        break;
      default:
        throw x;
      }
      return 3;
    } catch (int e) {
      return -e;
    }
  }
  return 0;
}

int retry(int times) {
  int count = 0;
again:
  try {
    ++count;
    if (count < times) {
      throw count;
    }
  } catch (int) {
    goto again;
  }
  return count;
}

int function_try_block(int x) try {
  if (x < 0) {
    throw x;
  }
  return x;
} catch (int e) {
  return -e;
}

// The locals of every function that the exception leaves are destroyed.
void recurse(int n) {
  Tracer tracer(n);
  if (n == 0) {
    throw 'x';
  }
  recurse(n - 1);
  printf("not reached\n");
}

int main() {
  printf("%d\n", leave_loop(3));
  printf("%d\n", leave_loop(5));
  printf("%d\n", leave_loop(9));
  printf("%d\n", leave_while());
  for (int i = 0; i < 5; ++i) {
    printf("%d\n", leave_switch(i));
  }
  printf("%d\n", retry(3));
  printf("%d %d\n", function_try_block(1), function_try_block(-2));
  try {
    Tracer tracer(10);
    recurse(2);
  } catch (char) {
    printf("caught\n");
  }
  return 0;
}
