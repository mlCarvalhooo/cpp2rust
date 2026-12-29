// translation-fail
void rethrow() { throw; }

int main() {
  try {
    throw 1;
  } catch (int) {
    try {
      rethrow();
    } catch (int) {
    }
  }
  return 0;
}
