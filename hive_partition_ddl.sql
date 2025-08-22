-- Hive表分区DDL语句示例
-- 1. 创建目标表（带分区）
CREATE TABLE IF NOT EXISTS target_table (
    id BIGINT,
    name STRING,
    age INT,
    email STRING,
    create_time TIMESTAMP
)
PARTITIONED BY (p_date STRING)
STORED AS PARQUET
LOCATION '/user/hive/warehouse/target_table';

-- 2. 创建源表（相似结构，但不分区）
CREATE TABLE IF NOT EXISTS source_table (
    id BIGINT,
    name STRING,
    age INT,
    email STRING,
    create_time TIMESTAMP
)
STORED AS PARQUET
LOCATION '/user/hive/warehouse/source_table';

-- 3. 向源表插入一些示例数据
INSERT INTO source_table VALUES 
(1, '张三', 25, 'zhangsan@example.com', '2024-01-15 10:30:00'),
(2, '李四', 30, 'lisi@example.com', '2024-01-15 11:20:00'),
(3, '王五', 28, 'wangwu@example.com', '2024-01-15 12:15:00');

-- 4. 为目标表添加新分区 p_date='2024-01-15'
ALTER TABLE target_table ADD PARTITION (p_date='2024-01-15');

-- 5. 从源表选择一条数据插入到目标表的新分区中
INSERT INTO target_table PARTITION (p_date='2024-01-15')
SELECT 
    id,
    name,
    age,
    email,
    create_time
FROM source_table 
WHERE id = 1
LIMIT 1;

-- 6. 验证插入结果
SELECT * FROM target_table WHERE p_date='2024-01-15';

-- 7. 查看表的分区信息
SHOW PARTITIONS target_table;

-- 8. 如果需要插入多条数据到分区，可以使用以下语句：
-- INSERT INTO target_table PARTITION (p_date='2024-01-15')
-- SELECT 
--     id,
--     name,
--     age,
--     email,
--     create_time
-- FROM source_table 
-- WHERE create_time >= '2024-01-15 00:00:00' 
--   AND create_time < '2024-01-16 00:00:00';

-- 9. 动态分区插入（根据数据自动创建分区）
-- SET hive.exec.dynamic.partition.mode=nonstrict;
-- INSERT INTO target_table PARTITION (p_date)
-- SELECT 
--     id,
--     name,
--     age,
--     email,
--     create_time,
--     DATE_FORMAT(create_time, 'yyyy-MM-dd') as p_date
-- FROM source_table;