ARG PG_MAJOR=19

FROM postgres:${PG_MAJOR} AS builder

ARG PG_MAJOR=19
ARG PG_JIEBA_REPO=https://github.com/jaiminpan/pg_jieba.git
ARG PGVECTOR_REPO=https://github.com/pgvector/pgvector.git

RUN apt-get update && apt-get install -y --no-install-recommends \
        ca-certificates \
        git \
        build-essential \
        cmake \
        postgresql-server-dev-${PG_MAJOR} \
    && rm -rf /var/lib/apt/lists/*

RUN git clone --depth 1 --recurse-submodules --shallow-submodules "${PG_JIEBA_REPO}" /tmp/pg_jieba \
    && mkdir -p /tmp/pg_jieba/build \
    && cd /tmp/pg_jieba/build \
    && cmake \
        -DPostgreSQL_TYPE_INCLUDE_DIR="$(pg_config --includedir-server)" \
        -DPostgreSQL_INCLUDE_DIR="$(pg_config --includedir)" \
        -DPostgreSQL_LIBRARY_DIR="$(pg_config --libdir)" \
        .. \
    && make -j"$(nproc)" \
    && make install

RUN git clone --depth 1 "${PGVECTOR_REPO}" /tmp/pgvector \
    && make -C /tmp/pgvector -j"$(nproc)" OPTFLAGS="" \
    && make -C /tmp/pgvector install

FROM postgres:${PG_MAJOR}

ARG PG_MAJOR=19

COPY --from=builder /usr/lib/postgresql/${PG_MAJOR}/lib/pg_jieba.so /usr/lib/postgresql/${PG_MAJOR}/lib/
COPY --from=builder /usr/share/postgresql/${PG_MAJOR}/extension/pg_jieba* /usr/share/postgresql/${PG_MAJOR}/extension/
COPY --from=builder /usr/share/postgresql/${PG_MAJOR}/tsearch_data/jieba* /usr/share/postgresql/${PG_MAJOR}/tsearch_data/
COPY --from=builder /usr/lib/postgresql/${PG_MAJOR}/lib/vector.so /usr/lib/postgresql/${PG_MAJOR}/lib/
COPY --from=builder /usr/share/postgresql/${PG_MAJOR}/extension/vector* /usr/share/postgresql/${PG_MAJOR}/extension/
