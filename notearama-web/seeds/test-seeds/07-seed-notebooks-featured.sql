-- Seed Featured Notebooks
-- These notebooks are marked as featured with high ratings and views

INSERT INTO notebooks (id, user_id, category, featured, views, rating, title, notebook_url, total_notes, platform_created_at, platform_updated_at, created_at, updated_at) VALUES
-- Technology Featured
('11111111-1111-1111-1111-111111111111', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 24, TRUE, 15000, 4.8, 'Advanced Python Programming', 'https://notearama.com/notebooks/advanced-python-programming', 125, NOW() - INTERVAL '6 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '6 months', NOW() - INTERVAL '1 day'),
('11111111-1111-1111-1111-111111111112', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 24, TRUE, 12500, 4.9, 'Machine Learning Fundamentals', 'https://notearama.com/notebooks/ml-fundamentals', 98, NOW() - INTERVAL '5 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '5 months', NOW() - INTERVAL '2 days'),
('11111111-1111-1111-1111-111111111113', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 24, TRUE, 18000, 4.7, 'Web Development Masterclass', 'https://notearama.com/notebooks/web-dev-masterclass', 156, NOW() - INTERVAL '8 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '8 months', NOW() - INTERVAL '1 day'),
('11111111-1111-1111-1111-111111111114', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 24, TRUE, 14200, 4.6, 'DevOps Best Practices', 'https://notearama.com/notebooks/devops-best-practices', 87, NOW() - INTERVAL '4 months', NOW() - INTERVAL '3 days', NOW() - INTERVAL '4 months', NOW() - INTERVAL '3 days'),
('11111111-1111-1111-1111-111111111115', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 24, TRUE, 16500, 4.9, 'Cloud Architecture Guide', 'https://notearama.com/notebooks/cloud-architecture', 112, NOW() - INTERVAL '7 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '7 months', NOW() - INTERVAL '2 days'),

-- Business Featured
('11111111-1111-1111-1111-111111111116', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 5, TRUE, 13500, 4.8, 'Startup Success Strategies', 'https://notearama.com/notebooks/startup-success', 95, NOW() - INTERVAL '5 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '5 months', NOW() - INTERVAL '1 day'),
('11111111-1111-1111-1111-111111111117', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 5, TRUE, 11200, 4.7, 'Digital Marketing Mastery', 'https://notearama.com/notebooks/digital-marketing', 78, NOW() - INTERVAL '4 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '4 months', NOW() - INTERVAL '2 days'),
('11111111-1111-1111-1111-111111111118', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 5, TRUE, 14800, 4.9, 'Leadership & Management', 'https://notearama.com/notebooks/leadership-management', 104, NOW() - INTERVAL '6 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '6 months', NOW() - INTERVAL '1 day'),

-- Science Featured
('11111111-1111-1111-1111-111111111119', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 22, TRUE, 9800, 4.8, 'Quantum Physics Explained', 'https://notearama.com/notebooks/quantum-physics', 134, NOW() - INTERVAL '9 months', NOW() - INTERVAL '3 days', NOW() - INTERVAL '9 months', NOW() - INTERVAL '3 days'),
('11111111-1111-1111-1111-111111111120', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 22, TRUE, 11500, 4.7, 'Biotechnology Innovations', 'https://notearama.com/notebooks/biotech-innovations', 89, NOW() - INTERVAL '5 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '5 months', NOW() - INTERVAL '2 days'),

-- Education Featured
('11111111-1111-1111-1111-111111111121', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 6, TRUE, 10500, 4.9, 'Effective Study Methods', 'https://notearama.com/notebooks/effective-study', 67, NOW() - INTERVAL '3 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '3 months', NOW() - INTERVAL '1 day'),
('11111111-1111-1111-1111-111111111122', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 6, TRUE, 12800, 4.8, 'Learning Languages Fast', 'https://notearama.com/notebooks/language-learning', 92, NOW() - INTERVAL '7 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '7 months', NOW() - INTERVAL '2 days'),

-- Health Featured
('11111111-1111-1111-1111-111111111123', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 13, TRUE, 13200, 4.7, 'Holistic Health Guide', 'https://notearama.com/notebooks/holistic-health', 85, NOW() - INTERVAL '6 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '6 months', NOW() - INTERVAL '1 day'),
('11111111-1111-1111-1111-111111111124', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 13, TRUE, 11900, 4.9, 'Nutrition & Wellness', 'https://notearama.com/notebooks/nutrition-wellness', 76, NOW() - INTERVAL '4 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '4 months', NOW() - INTERVAL '2 days'),

-- Finance Featured
('11111111-1111-1111-1111-111111111125', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 9, TRUE, 15800, 4.8, 'Investment Strategies 2024', 'https://notearama.com/notebooks/investment-strategies', 118, NOW() - INTERVAL '5 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '5 months', NOW() - INTERVAL '1 day'),
('11111111-1111-1111-1111-111111111126', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 9, TRUE, 14100, 4.9, 'Cryptocurrency Deep Dive', 'https://notearama.com/notebooks/crypto-deep-dive', 102, NOW() - INTERVAL '6 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '6 months', NOW() - INTERVAL '2 days'),
('11111111-1111-1111-1111-111111111127', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 9, TRUE, 12700, 4.7, 'Personal Finance Mastery', 'https://notearama.com/notebooks/personal-finance', 94, NOW() - INTERVAL '4 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '4 months', NOW() - INTERVAL '1 day'),

-- Art & Design Featured
('11111111-1111-1111-1111-111111111128', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 3, TRUE, 10800, 4.8, 'UI/UX Design Principles', 'https://notearama.com/notebooks/uiux-design', 88, NOW() - INTERVAL '5 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '5 months', NOW() - INTERVAL '2 days'),
('11111111-1111-1111-1111-111111111129', (SELECT id FROM users WHERE email = 'dave@notearama.com' LIMIT 1), 3, TRUE, 9500, 4.9, 'Digital Art Techniques', 'https://notearama.com/notebooks/digital-art', 71, NOW() - INTERVAL '3 months', NOW() - INTERVAL '1 day', NOW() - INTERVAL '3 months', NOW() - INTERVAL '1 day'),

-- Travel Featured
('11111111-1111-1111-1111-111111111130', (SELECT id FROM users WHERE email = 'user@notearama.com' LIMIT 1), 25, TRUE, 13700, 4.7, 'World Travel Guide 2024', 'https://notearama.com/notebooks/world-travel-2024', 156, NOW() - INTERVAL '8 months', NOW() - INTERVAL '2 days', NOW() - INTERVAL '8 months', NOW() - INTERVAL '2 days');
