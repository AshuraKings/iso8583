#!/bin/bash
docker compose down
sudo rm -rf ./.docker
docker system prune -f -a
docker volume prune -f
exit 0