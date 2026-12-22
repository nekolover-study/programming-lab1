#pragma once
#include "array.hpp"
#include "buffer.hpp"

template <class T> class CompleteTree {
  struct Node {
    T value;
    Node *left = nullptr, *right = nullptr;
  };
  Array<std::unique_ptr<Node>> nodes;

public:
  void insert(T x) {
    size_t i = nodes.size();
    nodes.push(std::make_unique<Node>(Node{std::move(x)}));
    if (i) {
      auto &p = nodes.at((i - 1) / 2);
      (i % 2 ? p->left : p->right) = nodes.at(i).get();
    }
  }
  bool contains(const T &x) {
    for (size_t i = 0; i < nodes.size(); ++i)
      if (nodes.at(i)->value == x)
        return true;
    return false;
  }
  bool complete() {
    Queue<Node *> q;
    if (nodes.size())
      q.push(nodes.at(0).get());
    bool gap = false;
    size_t count = 0;
    while (q.size()) {
      auto p = q.pop();
      if (!p) {
        gap = true;
        continue;
      }
      if (gap)
        return false;
      ++count;
      q.push(p->left);
      q.push(p->right);
    }
    return count == nodes.size();
  }
  std::vector<T> values() {
    std::vector<T> a;
    for (size_t i = 0; i < nodes.size(); ++i)
      a.push_back(nodes.at(i)->value);
    return a;
  }
};
