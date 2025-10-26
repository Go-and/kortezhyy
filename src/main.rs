fn main() {
    // 1. Создание кортежа
    let person: (&str, i32, bool) = ("Alice", 30, true);
    println!("Весь кортеж: {:?}", person);

    // 2. Доступ к элементам по индексу
    println!("Имя: {}", person.0);
    println!("Возраст: {}", person.1);
    println!("Активен: {}", person.2);

    // 3. Деструктуризация кортежа
    let (name, age, is_active) = person;
    println!("После деструктуризации: {} {} {}", name, age, is_active);

    // 4. Кортеж без указания типов (вывод типов)
    let point = (3.5, 2.8);
    println!("Точка: ({}, {})", point.0, point.1);

    // 5. Пустой кортеж - unit
    let empty = ();
    println!("Пустой кортеж: {:?}", empty);

    // 6. Кортеж из одного элемента (требует запятую)
    let single = (42,);
    println!("Одиночный кортеж: {:?}", single);

    // 7. Использование в возвращаемых значениях
    let result = calculate_stats(&[1, 2, 3, 4, 5]);
    println!("Сумма: {}, Среднее: {}", result.0, result.1);

    // 8. Изменяемый кортеж
    let mut mutable_tuple = ("hello", 42);
    mutable_tuple.0 = "world";
    println!("Измененный кортеж: {:?}", mutable_tuple);

    // 9. Сравнение кортежей
    let tuple1 = (1, "test");
    let tuple2 = (1, "test");
    if tuple1 == tuple2 {
        println!("Кортежи идентичны!");
    }

    // 10. Вложенные кортежи
    let nested = ((1, 2), ("a", "b"));
    println!("Первый элемент вложенного кортежа: {:?}", nested.0 .1);
}

// Функция, возвращающая кортеж
fn calculate_stats(numbers: &[i32]) -> (i32, f64) {
    let sum: i32 = numbers.iter().sum();
    let avg = sum as f64 / numbers.len() as f64;
    (sum, avg)
}
