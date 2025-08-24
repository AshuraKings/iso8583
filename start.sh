#!/bin/bash
docker compose pull
docker compose up -d --force-recreate --no-deps
sudo chown -R 1000:1000 ./.docker/zookeeper_data
sudo chown -R 1000:1000 ./.docker/zookeeper_log
sudo chown -R 1000:1000 ./.docker/kafka_data
docker system prune -f -a
docker volume prune -f
exit 0