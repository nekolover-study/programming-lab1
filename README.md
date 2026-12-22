# ЛР1. Структуры данных

Команды выполняются из корня репозитория. Программы читают один и тот же журнал. Запускайте по очереди.

```bash
g++ -std=c++20 -O2 cpp/main.cpp -o dbms
cargo build --manifest-path rust/Cargo.toml --release
./dbms --file state.txt --query "TINSERT t 8"
rust/target/release/lab1 --file state.txt --query "TINSERT t 4"
./dbms --file state.txt --query "TCOMPLETE t"
./dbms --file state.txt --query "PRINT t"
```

Синтаксис запроса — команда, имя и аргументы через пробелы. Один аргумент занимает одно слово. Индекс с нуля. Пустая структура создаётся префиксом типа и CREATE, например MCREATE a. Первая вставка также создаёт структуру.

| Тип | Команды после имени принимают указанные аргументы |
|---|---|
| Массив | MPUSH a x, MINSERT a i x, MSET a i x, MGET a i, MDEL a i, MLEN a |
| Односвязный список | FPUSH f x, FPUSHHEAD f x, FPUSHTAIL f x, FPUSHBEFORE f key x, FPUSHAFTER f key x |
| Удаление | FDEL f x, FDELHEAD f, FDELTAIL f, FDELBEFORE f key, FDELAFTER f key |
| Чтение | FGET f i, FFIND f x, FREVERSE f |
| Двусвязный список | Заменить F на L |
| Стек, очередь | SPUSH s x, SPOP s, SGET s. Для очереди префикс Q |
| Полное дерево | TINSERT t x, TGET t x, ISMEMBER t x, TCOMPLETE t |
| Все | PRINT имя |

Поиск в списках возвращает индекс первого вхождения либо −1. Соседи определяются по первому совпадению. Повреждённый журнал вызывает ошибку. Примеры фактических команд приведены в check.txt.
