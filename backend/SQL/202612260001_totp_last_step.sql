-- Un code de double authentification ne sert qu'une fois : le pas de temps (30 s) du dernier
-- code accepté. Ce code et les précédents sont refusés ensuite.
ALTER TABLE user_two_factor ADD COLUMN last_step INTEGER;
