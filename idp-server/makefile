.PHONY: wasm login register server run debug dev compile clean

clean:
	cd ../idp-server && rm -rf src/priv

wasm:
	cd ../api_wasm && wasm-pack build --target web --out-dir ../frontend/auth_service/src/assets/wasm_package
# 	cd ../api_wasm && wasm-pack build --target web --out-dir ../frontend/register_service/src/assets/wasm_package

login:
	cd ../frontend/auth_service && ng build --configuration production --base-href /auth/ --deploy-url /auth/ --output-path ../../idp-server/src/priv/auth_service

register:
	cd ../frontend/register_service && ng build --configuration production --base-href /register/ --deploy-url /register/ --output-path ../../idp-server/src/priv/register_service

server:
	cd ../idp-server && cargo run

server-debug:
	cd ../idp-server && RUST_LOG=debug cargo run

server-dev:
	cd ../idp-server && RUST_LOG=debug cargo watch -x run

run: clean wasm login server

watch: clean wasm login
	cd ../idp-server && cargo watch -i src/priv -x run

debug: wasm login server-debug

dev: wasm login server-dev
	
compile: wasm login 

# DATABASE CREATION
DB_NAME=idp_db
USER=idp_admin
PASSWORD=poiuytre@73!

.PHONY: createdb dropdb dropuser createuser psql teardown setup reset

createdb:
	psql -U postgres -c "CREATE DATABASE $(DB_NAME) OWNER $(USER);"

dropdb:
	psql -U postgres -c "DROP DATABASE IF EXISTS $(DB_NAME) WITH (FORCE);"

dropuser:
	psql -U postgres -c "DROP USER IF EXISTS $(USER);"

createuser:
	psql -U postgres -c "CREATE USER $(USER) WITH PASSWORD '$(PASSWORD)';"
	psql -U postgres -c "ALTER ROLE $(USER) WITH SUPERUSER;"

psql:
	psql -d $(DB_NAME) -U $(USER)

# drop the database first, then the role that owns it
teardown: dropdb dropuser

# create the role first, then the database it will own
setup: createuser createdb

reset: teardown setup

# make teardown DB_NAME=idp_db USER=idp_admin
# make reset DB_NAME=idp_db USER=idp_admin PASSWORD=secret