#!/bin/bash
set -e

BROKER="kafka:29092"   # conectar usando hostname do container Kafka
TOPIC="payments"
PARTITIONS=3
REPLICATION=1
RETRIES=20
DELAY=5

echo "Esperando Kafka inicializar..."

for i in $(seq 1 $RETRIES); do
    if kafka-topics --list --bootstrap-server $BROKER >/dev/null 2>&1; then
        echo "Kafka está no ar!"
        break
    fi
    echo "Tentativa $i: Kafka ainda não pronto, aguardando $DELAY segundos..."
    sleep $DELAY
done

echo "Criando tópico $TOPIC (se ainda não existir)..."
kafka-topics --create --topic $TOPIC --partitions $PARTITIONS --replication-factor $REPLICATION --if-not-exists --bootstrap-server $BROKER

echo "Tópico criado com sucesso!"
