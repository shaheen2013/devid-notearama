# Running the seed files

PGPASSWORD=password psql --host 192.168.0.35 -U -postgres -d postgres -p 5432 -f 01-seed-admin_roles.sql 


## Database Configuration (from docker-compose.yml)
- **Database:** database_name
- **User:** database_user
- **Password:** database_password
- **Port:** database_prot
- **Container:** container_name (for docker image)

## Option 1: Run seeds using Docker exec (RECOMMENDED)
Run all seed files in order:
```bash
cd seeds

# Basic data (required first)
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 01-seed-admin_roles.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 02-seed-admins.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 03-seed-user_roles.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 04-seed-users.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 05-seed-categories.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 06-seed-sitemapindex.sql

# Extended categories (300+ categories)
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 11-seed-categories-extended.sql

# Notebook seeds (run after categories and users)
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 07-seed-notebooks-featured.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 08-seed-notebooks-most-read.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 09-seed-notebooks-highest-rated.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 10-seed-notebooks-new-arrivals.sql
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 12-seed-notebooks-general.sql
```

## Option 2: Run seeds using psql (if installed locally)
```bash
cd seeds

# Basic data (required first)
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 01-seed-admin_roles.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 02-seed-admins.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 03-seed-user_roles.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 04-seed-users.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 05-seed-categories.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 06-seed-sitemapindex.sql

# Extended categories (300+ categories)
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 11-seed-categories-extended.sql

# Notebook seeds (run after categories and users)
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 07-seed-notebooks-featured.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 08-seed-notebooks-most-read.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 09-seed-notebooks-highest-rated.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 10-seed-notebooks-new-arrivals.sql
PGPASSWORD=hudai psql --host localhost -U hudai -d hudai -p 5432 -f 12-seed-notebooks-general.sql
```

## Option 3: Run all seeds at once with Docker exec
```bash
cd seeds

# Run basic seeds first (01-06)
for f in 0*.sql; do 
  echo "Running $f..."
  docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < "$f"
done

# Run extended categories
echo "Running 11-seed-categories-extended.sql..."
docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < 11-seed-categories-extended.sql

# Run notebook seeds (07-10, 12)
for f in 07-seed-notebooks-featured.sql 08-seed-notebooks-most-read.sql 09-seed-notebooks-highest-rated.sql 10-seed-notebooks-new-arrivals.sql 12-seed-notebooks-general.sql; do 
  echo "Running $f..."
  docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < "$f"
done
```

## Seed File Summary

### Basic Seeds (Required)
- **01-seed-admin_roles.sql** - 2 admin roles
- **02-seed-admins.sql** - 2 admin accounts
- **03-seed-user_roles.sql** - 3 user roles
- **04-seed-users.sql** - 2 user accounts
- **05-seed-categories.sql** - 25 basic categories
- **06-seed-sitemapindex.sql** - 1 sitemap entry

### Extended Data
- **11-seed-categories-extended.sql** - 300+ additional categories covering:
  - Creative & Arts (18 categories)
  - Technology Extended (21 categories)
  - Business & Finance Extended (22 categories)
  - Health & Wellness Extended (19 categories)
  - Food & Culinary Extended (18 categories)
  - Sports & Fitness Extended (27 categories)
  - Science Extended (20 categories)
  - Languages (16 categories)
  - And many more specialized categories

### Notebook Seeds (120+ notebooks total)
- **07-seed-notebooks-featured.sql** - 20 featured notebooks (high views, ratings 4.6-4.9)
- **08-seed-notebooks-most-read.sql** - 30 most-read notebooks (10,000-125,000 views)
- **09-seed-notebooks-highest-rated.sql** - 35 highest-rated notebooks (ratings 4.7-5.0)
- **10-seed-notebooks-new-arrivals.sql** - 40 new arrivals (created in last 3 months)
- **12-seed-notebooks-general.sql** - 40 general notebooks (mixed stats and ages)

### Notebook Features
All notebook seeds include:
- Varied view counts (450 to 125,000 views)
- Ratings from 3.8 to 5.0
- Different creation dates (from 3 years ago to 2 days ago)
- Multiple categories coverage
- Realistic note counts (45-312 notes per notebook)
- Recent update timestamps 