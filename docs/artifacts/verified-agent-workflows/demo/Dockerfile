# The 13 steps of the demonstration in a container. The network is needed only while it is built:
#
#   docker build -t oma-demo .
#   docker run --rm --network none oma-demo             # prints the steps, as in output-27.6.1.txt
#   docker run --rm -it --network none oma-demo bash    # to type them yourself, in the folder node-semver

# node:26.15.1-bookworm-slim on 27 December 2026, for amd64, arm64 and ppc64le
FROM node@sha256:91800df00693b328158b9ed5ed77eb28d63afdba500fed37789eed57dc17e214

# perl has shasum. procps has ps, with which OMA watches the agents that it starts
RUN apt-get update \
  && apt-get install -y --no-install-recommends ca-certificates git jq perl procps \
  && rm -rf /var/lib/apt/lists/*

# npm takes no package that is newer than this day, so OMA and node-semver get the same dependencies in every build
ENV npm_config_before=2026-12-27
# The release of the study. Newer ones with a stored output are 29.12.1 and 29.15.1: docker build --build-arg OMA=29.15.1 -t oma-demo .
ARG OMA=27.6.1
RUN npm install --global --ignore-scripts --no-fund --no-audit "oh-my-agent@$OMA"

USER node
RUN mkdir /home/node/demo
WORKDIR /home/node/demo
COPY --chown=node:node . .
RUN ./setup.sh

WORKDIR /home/node/demo/node-semver
CMD ["../walkthrough.sh"]
