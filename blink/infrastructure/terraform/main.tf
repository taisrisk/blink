provider "aws" {
  region = "us-west-2"
}

resource "aws_eks_cluster" "blink_cluster" {
  name     = "blink-production-cluster"
  role_arn = aws_iam_role.eks_cluster.arn

  vpc_config {
    subnet_ids = aws_subnet.blink_subnets[*].id
  }
}
