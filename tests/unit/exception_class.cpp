// translation-fail
struct Error {
  int code;
};

int main() {
  try {
    throw Error{1};
  } catch (const Error &) {
  }
  return 0;
}
