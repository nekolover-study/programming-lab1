#pragma once
#include <cstddef>
#include <stdexcept>
#include <type_traits>
#include <utility>
#include <vector>

struct NoPrev {};
template <class T, bool Double> class List {
  struct Node {
    T value;
    Node *next = nullptr;
    std::conditional_t<Double, Node *, NoPrev> prev{};
  };
  Node *head = nullptr, *tail = nullptr;
  size_t n = 0;
  Node *node(size_t i) const {
    if (i >= n)
      throw std::out_of_range("index");
    if constexpr (Double) {
      if (i >= n / 2) {
        Node *p = tail;
        for (size_t j = n - 1; j > i; --j)
          p = p->prev;
        return p;
      }
    }
    auto p = head;
    while (i--)
      p = p->next;
    return p;
  }

public:
  List() = default;
  List(const List &) = delete;
  List &operator=(const List &) = delete;
  ~List() {
    while (head) {
      auto p = head;
      head = p->next;
      delete p;
    }
  }
  size_t size() const { return n; }
  T &at(size_t i) { return node(i)->value; }
  void insert(size_t i, T x) {
    if (i > n)
      throw std::out_of_range("index");
    Node *before = i == n ? tail : (i ? node(i - 1) : nullptr);
    Node *after = before ? before->next : head;
    auto p = new Node{std::move(x), after};
    if constexpr (Double) {
      p->prev = before;
      if (after)
        after->prev = p;
    }
    if (before)
      before->next = p;
    else
      head = p;
    if (!after)
      tail = p;
    ++n;
  }
  void push(T x) { insert(n, std::move(x)); }
  T erase(size_t i) {
    Node *p = node(i);
    Node *before;
    if constexpr (Double)
      before = p->prev;
    else
      before = i ? node(i - 1) : nullptr;
    if (before)
      before->next = p->next;
    else
      head = p->next;
    if constexpr (Double) {
      if (p->next)
        p->next->prev = before;
    }
    if (tail == p)
      tail = before;
    T v = std::move(p->value);
    delete p;
    --n;
    return v;
  }
  size_t find(const T &x) const {
    size_t i = 0;
    for (auto p = head; p; p = p->next, ++i)
      if (p->value == x)
        return i;
    throw std::invalid_argument("missing value");
  }
  void relative(const T &key, bool after, T value) {
    insert(find(key) + after, std::move(value));
  }
  T remove(const T &key, int offset = 0) { return erase(find(key) + offset); }
  std::vector<T> values() const {
    std::vector<T> a;
    for (auto p = head; p; p = p->next)
      a.push_back(p->value);
    return a;
  }
};
