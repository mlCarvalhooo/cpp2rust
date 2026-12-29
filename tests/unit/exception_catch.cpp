#include <stdio.h>

// The handlers match on the exact C++ type, in order.
void throw_kind(int kind) {
  switch (kind) {
  case 0:
    throw 1;
  case 1:
    throw 2L;
  case 2:
    throw 3LL;
  case 3:
    throw 'c';
  case 4:
    throw true;
  case 5:
    throw 1.5f;
  default:
    throw 2.5;
  }
}

void catch_kind(int kind) {
  try {
    throw_kind(kind);
    printf("not reached\n");
  } catch (int e) {
    printf("int %d\n", e);
  } catch (const long &e) {
    printf("long %ld\n", e);
  } catch (long long e) {
    printf("long long %lld\n", e);
  } catch (char &e) {
    printf("char %c\n", e);
  } catch (bool) {
    printf("bool\n");
  } catch (float e) {
    printf("float %f\n", e);
  } catch (...) {
    printf("other\n");
  }
}

// size_t is unsigned long.
void catch_alias() {
  size_t size = 5;
  try {
    throw size;
  } catch (unsigned long e) {
    printf("unsigned long %lu\n", e);
  }
}

// A rethrown exception has the changes made through a reference, but not those
// made to a copy.
void rethrow() {
  try {
    try {
      try {
        throw 1;
      } catch (int &e) {
        e += 10;
        throw;
      }
    } catch (int e) {
      e += 100;
      throw;
    }
  } catch (int e) {
    printf("rethrown %d\n", e);
  }
}

// An exception thrown by a handler goes to the outer try.
int throw_in_handler() {
  try {
    try {
      throw 1;
    } catch (int e) {
      throw e + 1;
    } catch (...) {
      return 0;
    }
  } catch (int e) {
    return e;
  }
  return -1;
}

int positive(int x) { return x > 0 ? x : throw x; }

int main() {
  for (int kind = 0; kind < 7; ++kind) {
    catch_kind(kind);
  }
  catch_alias();
  rethrow();
  printf("%d\n", throw_in_handler());
  try {
    printf("%d\n", positive(3));
    printf("%d\n", positive(-3));
  } catch (int e) {
    printf("not positive: %d\n", e);
  }
  return 0;
}
