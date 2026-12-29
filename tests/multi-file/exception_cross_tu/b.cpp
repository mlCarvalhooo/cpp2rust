#include "check.h"

int check(int x) {
  if (x == 0) {
    throw 5;
  }
  return x;
}

int try_check(int (*fn)(int), int x) {
  try {
    return fn(x);
  } catch (int e) {
    return e;
  }
}
