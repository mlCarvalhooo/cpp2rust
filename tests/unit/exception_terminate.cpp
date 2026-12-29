// nondet-result
// The program is terminated, as in C++, which the tests can't compare.
#include <stdio.h>

int check(int x) {
  if (x == 0) {
    throw 0;
  }
  return x;
}

int global = check(1);

struct Guard {
  int x;
  Guard(int x) : x(x) {}
  ~Guard() { check(x); }
};

int never_throws(int x) noexcept {
  try {
    check(x);
  } catch (char) {
    return 1;
  }
  return check(x);
}

int main() {
  check(global);
  {
    Guard guard(1);
  }
  try {
    never_throws(1);
    never_throws(0);
  } catch (int) {
    printf("not reached\n");
  }
  return 0;
}
