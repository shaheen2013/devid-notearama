# images
# images
# images
A few notes.

The current repository assumes:
1) That you have a postgres server running on your local machine
2) that you have a redis server running on your local machine
3) you have docker running on your local machine.
4) You need to have Rust development tools installed.
5) You need clamav running as a service on your machine

Update the docker-compose.apps-only.yml for the database credentials.
run the migrations and seeds in the notearama-web directory

First time building and anytime you edit the database or queries to access the db, run "cargo sqlx prepare" from a terminal in either the notearama-web or notearama-admin directory.

To build and run container, from the images directory, run ./run-apps-only.sh from a terminal.

the admin is accessible from localhost:7001 and the user website is accessible from localhost:6001
