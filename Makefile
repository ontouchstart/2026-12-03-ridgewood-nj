all:	up test down
	
up:
	docker compose up -d

down:
	docker compose down

test:	unit-test curl-test mcp-test

unit-test:
	docker compose run --rm ridgewood_marketing_api cargo test -- --no-capture
	docker compose run --rm ridgewood_web_api cargo test -- --no-capture
	docker compose run --rm ridgewood_e2e_test cargo test -- --no-capture

curl-test: 
	curl -s http://localhost:3000/towns/ridgewood | jq .

mcp-test:
	curl -s http://localhost:3000/mcp/tools | jq .
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{ "jsonrpc": "2.0", "id": 1, "method": "initialize", "params": { "protocolVersion": "2024-11-05", "capabilities": {}, "clientInfo": {"name": "test-client", "version": "1.0.0"} } }' | jq .
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "get_influencers", "arguments": { "town_name": "Ridgewood" } } }' | jq .
	curl -sX POST http://localhost:3000/mcp/message -H "Content-Type: application/json" -d '{ "jsonrpc": "2.0", "id": 3, "method": "tools/call", "params": { "name": "get_marketing_strategy", "arguments": { "town_name": "Ridgewood" } } }' | jq .

ridgewood_marketing_api_dev:
	docker compose run --rm ridgewood_marketing_api bash

ridgewood_web_api_dev:
	docker compose run --rm ridgewood_web_api bash

ridgewood_e2e_test_dev:
	docker compose run --rm ridgewood_e2e_test bash

build:
	docker compose build
