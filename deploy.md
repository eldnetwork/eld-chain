# Deploy the cluster to EC2

The node process is the `eld-tendermint` image (`TM_RS_IMAGE` in `deploy/.env`). Copying files to the host does not start it.

Copy `deploy/docker/remote/cluster` to `~/cluster` on the host. SSH settings and image tags come from `deploy/.env`.

```sh
./deploy/scripts/docker/remote/cluster/copy-cluster-to-ec2.sh
./deploy/scripts/docker/remote/cluster/connect-ec2.sh
```

Start and stop SSH to the host and run Compose in `~/cluster`:

```sh
./deploy/scripts/docker/remote/cluster/cluster-start-without-history-ghcr-unified.sh
./deploy/scripts/docker/remote/cluster/cluster-start-without-history-ghcr-unified.sh --with-faucet --with-analytics
./deploy/scripts/docker/remote/cluster/cluster-stop-ghcr-unified.sh
```
