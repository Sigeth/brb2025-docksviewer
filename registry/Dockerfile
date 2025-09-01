
# Build boats
FROM gcr.io/kaniko-project/executor:debug as boats
WORKDIR /workspace
COPY ./images/boats .
RUN tar -C /workspace -zcvf /context.tar.gz .

RUN /kaniko/executor \
    --dockerfile=./Dockerfile \
    --destination=boats:latest \
    --context=tar:///context.tar.gz \
    --tarPath=/tmp/boats.tar \
    --no-push 


# Build docksviewer
FROM gcr.io/kaniko-project/executor:debug as docksviewer
WORKDIR /workspace
COPY ./images/docksviewer .
RUN tar -C /workspace -zcvf /context.tar.gz .

RUN /kaniko/executor \
    --dockerfile=./Dockerfile \
    --destination=docksviewer:latest \
    --context=tar:///context.tar.gz \
    --tarPath=/tmp/docksviewer.tar \
    --no-push 


FROM registry:3.0

RUN apk add --no-cache bash skopeo curl

COPY ./registry-config.yml /etc/distribution/config.yml

COPY --from=docksviewer /tmp/docksviewer.tar /docker-images/docksviewer.tar
COPY --from=boats /tmp/boats.tar /docker-images/boats.tar

COPY entrypoint.sh /usr/local/bin/preload-and-serve.sh
RUN chmod +x /usr/local/bin/preload-and-serve.sh

ENTRYPOINT ["/usr/local/bin/preload-and-serve.sh"]
