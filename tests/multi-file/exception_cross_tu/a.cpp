#include <stdio.h>

#include "check.h"

// Nothing in this file throws, but its functions propagate the exceptions of
// the other file.
int twice(int x) { return check(x) * 2; }

int main() {
  printf("%d\n", twice(1));
  printf("%d\n", try_check(twice, 0));
  return 0;
}
