FROM postgres:16-alpine

ENV POSTGRES_USER=cvv_user
ENV POSTGRES_PASSWORD=vlad123
ENV POSTGRES_DB=cvv_db

COPY init.sql /docker-entrypoint-initdb.d/

EXPOSE 5432