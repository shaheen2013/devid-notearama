for f in *.sql; do 
  echo "Running $f..."
  docker exec -i notearama-web-psql_bp-1 psql -U hudai -d hudai < "$f"
done