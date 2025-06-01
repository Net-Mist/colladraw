alias s := start-db
alias p := publish

start-db:
    spacetime start --data-dir spacetime_data

publish:
    spacetime publish --project-path server quickstart-chat