// translation-fail
#include <cassert>

int half(int x) { return x / 2; }

int main() {
  try {
    assert(half(4) == 2);
  } catch (int) {
    return 1;
  }
  return 0;
}
