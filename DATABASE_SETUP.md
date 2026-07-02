# Database Setup
Set up the database with the following commands. Exchange 'secret' for the real password

```bash
# 1. Connect directly to the master console root shell space
sudo -iu postgres psql
```

```sql
-- Create a dedicated application developer login role
CREATE ROLE crossword_toolkit_user WITH LOGIN PASSWORD 'secret';

-- Stand up the specific target database assigned to your workspace .env schema
CREATE DATABASE crossword_toolkit OWNER crossword_toolkit_user;

-- Grant permissions to your service worker profile pointer
GRANT ALL PRIVILEGES ON DATABASE crossword_toolkit TO crossword_toolkit_user;

-- Exit the psql sub-shell execution layer
\q
```