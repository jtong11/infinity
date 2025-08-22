-- Hive表分区DDL语句 - 简洁版本

-- 1. 为目标表添加新分区
ALTER TABLE target_table ADD PARTITION (p_date='2024-01-15');

-- 2. 从源表选择一条数据插入到新分区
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

-- 3. 验证结果
SELECT * FROM target_table WHERE p_date='2024-01-15';