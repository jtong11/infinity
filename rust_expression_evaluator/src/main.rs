use expression_evaluator::ExpressionEvaluator;
use std::io::{self, Write};

fn main() {
    println!("欢迎使用Rust表达式执行器！");
    println!("支持的操作符: +, -, *, /, ^ (幂运算)");
    println!("支持括号和负数");
    println!("输入 'quit' 或 'exit' 退出程序");
    println!("输入 'help' 查看帮助");
    println!("输入 'test' 运行测试示例");
    println!();

    let evaluator = ExpressionEvaluator::new();

    loop {
        print!("请输入表达式: ");
        io::stdout().flush().unwrap();

        let mut input = String::new();
        io::stdin().read_line(&mut input).unwrap();
        let input = input.trim();

        match input {
            "quit" | "exit" => {
                println!("再见！");
                break;
            }
            "help" => {
                print_help();
                continue;
            }
            "test" => {
                run_test_examples(&evaluator);
                continue;
            }
            "" => continue,
            _ => {
                match evaluator.evaluate(input) {
                    Ok(result) => {
                        println!("结果: {}", result);
                    }
                    Err(e) => {
                        println!("错误: {}", e);
                    }
                }
            }
        }
        println!();
    }
}

fn run_test_examples(evaluator: &ExpressionEvaluator) {
    println!("\n=== 运行测试示例 ===");
    
    let test_cases = vec![
        ("2 + 3", 5.0),
        ("10 - 4", 6.0),
        ("3 * 4", 12.0),
        ("15 / 3", 5.0),
        ("2 + 3 * 4", 14.0),
        ("(2 + 3) * 4", 20.0),
        ("2 ^ 3", 8.0),
        ("-5 + 3", -2.0),
        ("3.14 + 2.86", 6.0),
        ("10.5 / 2.5", 4.2),
    ];
    
    for (expression, expected) in test_cases {
        match evaluator.evaluate(expression) {
            Ok(result) => {
                if (result - expected).abs() < 1e-10 {
                    println!("✅ {} = {} (正确)", expression, result);
                } else {
                    println!("❌ {} = {} (期望: {})", expression, result, expected);
                }
            }
            Err(e) => {
                println!("❌ {} 错误: {}", expression, e);
            }
        }
    }
    
    println!("\n=== 错误处理测试 ===");
    
    let error_cases = vec![
        ("5 / 0", "除零错误"),
        ("2 +", "语法错误"),
        ("2 @ 3", "词法错误"),
        ("((2 + 3)", "括号不匹配"),
    ];
    
    for (expression, expected_error) in error_cases {
        match evaluator.evaluate(expression) {
            Ok(result) => {
                println!("❌ {} = {} (应该出错: {})", expression, result, expected_error);
            }
            Err(e) => {
                println!("✅ {} 正确捕获错误: {}", expression, e);
            }
        }
    }
    println!();
}

fn print_help() {
    println!();
    println!("=== 表达式执行器帮助 ===");
    println!("支持的运算符:");
    println!("  +  加法");
    println!("  -  减法");
    println!("  *  乘法");
    println!("  /  除法");
    println!("  ^  幂运算");
    println!("  ( ) 括号");
    println!();
    println!("示例表达式:");
    println!("  2 + 3 * 4");
    println!("  (2 + 3) * 4");
    println!("  2 ^ 3");
    println!("  -5 + 3");
    println!("  3.14 * 2");
    println!();
}