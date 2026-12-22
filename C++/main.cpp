#include "array.hpp"
#include "buffer.hpp"
#include "list.hpp"
#include "tree.hpp"
#include <algorithm>
#include <string>
#include <fstream>
#include <iostream>
#include <map>
#include <sstream>
using namespace std;
using Args = vector<string>;
string truth(bool b) { return b ? "TRUE" : "FALSE"; }
string show(Args v) {
  string r;
  for (auto &x : v) {
    if (!r.empty())
      r += " ";
    r += x;
  }
  return "[" + r + "]";
}
size_t indexOf(const string &s) {
  size_t pos;
  auto i = stoull(s, &pos);
  if (pos != s.size() || s[0] == '-')
    throw invalid_argument("index");
  return i;
}
template <bool D> string listCmd(List<string, D> &l, string op, const Args &a) {
  if (op == "PRINT")
    return show(l.values());
  if (op == "REVERSE") {
    auto v = l.values();
    reverse(v.begin(), v.end());
    return show(v);
  }
  if (op == "DELHEAD")
    return l.erase(0);
  if (op == "DELTAIL")
    return l.erase(l.size() - 1);
  auto x = a.at(2);
  if (op == "FIND") {
    try {
      return to_string(l.find(x));
    } catch (const invalid_argument &) {
      return "-1";
    }
  }
  if (op == "GET")
    return l.at(indexOf(x));
  if (op == "DEL" || op == "DELBEFORE" || op == "DELAFTER")
    return l.remove(x, (op == "DELAFTER") - (op == "DELBEFORE"));
  if (op == "PUSHHEAD")
    l.insert(0, x);
  else if (op == "PUSH" || op == "PUSHTAIL")
    l.push(x);
  else if (op == "PUSHBEFORE" || op == "PUSHAFTER") {
    l.relative(x, op == "PUSHAFTER", a.at(3));
    return a[3];
  } else
    throw invalid_argument("operation");
  return x;
}
struct Store {
  char kind = 0;
  Array<string> m;
  List<string, false> f;
  List<string, true> l;
  Stack<string> s;
  Queue<string> q;
  CompleteTree<string> t;
  string run(const Args &a, bool &changed) {
    string cmd = a[0] == "ISMEMBER" ? "TGET" : a[0];
    if (cmd == "PRINT")
      cmd = string(1, kind) + "PRINT";
    if (kind && kind != cmd[0])
      throw invalid_argument("wrong type");
    kind = cmd[0];
    auto op = cmd.substr(1);
    changed = op != "PRINT" && op != "GET" && op != "FIND" && op != "LEN" &&
              op != "REVERSE" && op != "COMPLETE";
    size_t count =
        (op == "PRINT" || op == "CREATE" || op == "POP" || op == "REVERSE" ||
         op == "DELTAIL" || op == "DELHEAD" || op == "LEN" ||
         op == "COMPLETE" || cmd == "SGET" || cmd == "QGET")
            ? 2
            : (op == "PUSHBEFORE" || op == "PUSHAFTER" ||
                       (op == "INSERT" && kind == 'M') || op == "SET"
                   ? 4
                   : 3);
    if (a.size() != count)
      throw invalid_argument("arity");
    if (op == "CREATE" && string("MFLQST").find(kind) != string::npos)
      return "OK";
    if (kind == 'F')
      return listCmd(f, op, a);
    if (kind == 'L')
      return listCmd(l, op, a);
    if (kind == 'M') {
      if (op == "PRINT")
        return show(m.values());
      if (op == "LEN")
        return to_string(m.size());
      if (op == "PUSH") {
        m.push(a.at(2));
        return a[2];
      }
      size_t i = indexOf(a.at(2));
      if (op == "GET")
        return m.at(i);
      if (op == "SET")
        return m.at(i) = a.at(3);
      if (op == "DEL")
        return m.erase(i);
      if (op == "INSERT") {
        m.insert(i, a.at(3));
        return a[3];
      }
    }
    if (kind == 'S' || kind == 'Q') {
      bool stack = kind == 'S';
      if (op == "PUSH") {
        if (stack)
          s.push(a.at(2));
        else
          q.push(a.at(2));
        return a[2];
      }
      if (op == "POP")
        return stack ? s.pop() : q.pop();
      if (op == "GET")
        return stack ? s.front() : q.front();
      if (op == "PRINT")
        return show(stack ? s.values() : q.values());
    }
    if (kind == 'T') {
      if (op == "INSERT") {
        t.insert(a.at(2));
        return a[2];
      }
      if (op == "GET")
        return truth(t.contains(a.at(2)));
      if (op == "COMPLETE")
        return truth(t.complete());
      if (op == "PRINT")
        return show(t.values());
    }
    throw invalid_argument("unknown command");
  }
};
int main(int argc, char **argv) try {
  if (argc != 5 || string(argv[1]) != "--file" || string(argv[3]) != "--query")
    throw invalid_argument("--file path --query command");
  map<string, Store> db;
  bool changed;
  auto execute = [&](string line) {
    istringstream in(line);
    Args a;
    string x;
    while (in >> x)
      a.push_back(x);
    return db[a.at(1)].run(a, changed);
  };
  ifstream src(argv[2]);
  string line;
  while (getline(src, line))
    execute(line);
  src.close();
  string query = argv[4];
  if (query.find_first_of("\r\n") != string::npos)
    throw invalid_argument("one command");
  auto result = execute(query);
  if (changed) {
    ofstream out(argv[2], ios::app);
    if (!(out << query << endl))
      throw runtime_error("write");
  }
  cout << result << endl;
} catch (const exception &e) {
  cerr << "ERROR " << e.what() << endl;
  return 1;
}
