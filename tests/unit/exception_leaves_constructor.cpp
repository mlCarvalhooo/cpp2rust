// panic
// Constructors can't propagate an exception yet, but their arguments can throw.
#include <stdio.h>

int check(int x) {
  if (x == 0) {
    throw 0;
  }
  return x;
}

struct Checked {
  int value;
  Checked(int value) : value(check(value)) {}
};

int main() {
  try {
    Checked a(1);
    Checked b(check(0));
    return 1;
  } catch (int) {
    printf("caught\n");
  }
  try {
    Checked a(0);
    return 1;
  } catch (int) {
  }
  return 0;
}
