package com.example.shop.settings;

import org.springframework.beans.factory.annotation.Value;
import org.springframework.stereotype.Component;

// source: invented
@Component
public class ArchiveBucketSettings {

    @Value("${archive.bucket.name:test-bucket}")
    private String bucketName;

    @Value("${archive.bucket.region:eu-west-1}")
    private String region;

    public String bucketName() {
        return bucketName;
    }
}
