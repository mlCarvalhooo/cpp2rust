// translation-fail
struct Checked {
  int value;
  Checked(int x) try : value(x) {
    if (x == 0) {
      throw x;
    }
  } catch (int) {
  }
};

int main() {
  try {
    Checked checked(0);
  } catch (int) {
  }
  return 0;
}
