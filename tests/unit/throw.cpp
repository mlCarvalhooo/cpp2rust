// translation-fail
#include <cassert>

int half(int x) {
  if (x % 2) {
    throw x;
  }
  return x / 2;
}

int main() {
  assert(half(4) == 2);
  return 0;
}
